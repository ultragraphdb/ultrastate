// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The receipt of a fixture check crate: written only when every check passes, compared by
//! `--verify` above its section "Run", and refused with a control the checks do not catch.

use std::path::{Path, PathBuf};
use std::process::Output;

use super::check_workspace::{check, scratch, target};
use super::workspace;

/// The run of `name`'s check binary in mode `receipt` with `args`, writing to `file`.
fn receipt(name: &str, file: &Path, args: &[&str]) -> Output {
    let _dir = workspace();
    let to = format!("--receipt={}", file.display());
    let mut all = vec!["receipt", to.as_str()];
    all.extend(args);
    check(name, &all)
}

/// What `output` printed on standard output and on standard error.
fn printed(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The file of a receipt in the scratch folder `case`.
fn receipt_file(case: &str) -> PathBuf {
    scratch(case).join("fixture.receipt.md")
}

#[test]
fn a_passing_fixture_writes_its_receipt_and_verify_accepts_it_at_other_threads() {
    let file = receipt_file("receipt_mixed");
    let output = receipt("mixed", &file, &["--threads=1"]);
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(0), "{out}\n{err}");
    assert!(
        out.contains(&format!("receipt: written to {}", file.display())),
        "{out}"
    );
    let text = std::fs::read_to_string(&file).unwrap();
    for part in [
        "# Receipt of `mixed`\n",
        "- Bounds: none\n",
        "- Invariants: `TypeOK`\n- Properties: none\n",
        "- **Invariants of the specification.** `TypeOK` holds in every reachable state of the \
         cluster specification. *Model-checked by `tla-rs`* on its ",
        "*Model-checked by `tla-rs`* on its 96 distinct states (497 generated, depth 8 \
         counting the initial state as 1).\n",
        "*Explored by `ultrastate_sweep`* on all 96 reachable states (496 steps, depth 7) and \
         *compared by `tla-rs`*: 496 successors generated (496 distinct), 496 from `tla-rs` (496 \
         distinct).\n",
        "α's inverse gives each of the 96 reachable states back from its α",
        "- **Bisimulation.** ",
        "## Disagreements\n\nNone.",
        "- That the checks catch a bug: no control was run.\n",
        "- Generator: `ultrastate_codegen 0.1.0 (gen)`: ",
        "- `MixedCluster.cfg`: `",
        "- `MixedNode`: `",
        "## Run\n\nNot compared by `--verify`",
        "- Threads: 1\n",
    ] {
        assert!(text.contains(part), "{part} in\n{text}");
    }
    let verified = receipt("mixed", &file, &["--threads=3", "--verify"]);
    let (verified_out, verified_err) = printed(&verified);
    assert_eq!(
        verified.status.code(),
        Some(0),
        "{verified_out}\n{verified_err}"
    );
    let agrees = format!("receipt: {} agrees", file.display());
    assert!(verified_out.contains(&agrees), "{verified_out}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), text);
}

#[test]
fn verify_refuses_a_receipt_that_differs_above_the_run_and_ignores_the_run() {
    let file = receipt_file("receipt_verify");
    let output = receipt("mixed", &file, &["--threads=2"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", printed(&output));
    let text = std::fs::read_to_string(&file).unwrap();
    let timed = text.replace("- Threads: 2", "- Threads: 64");
    std::fs::write(&file, &timed).unwrap();
    let timed_verify = receipt("mixed", &file, &["--threads=2", "--verify"]);
    assert_eq!(
        timed_verify.status.code(),
        Some(0),
        "{:?}",
        printed(&timed_verify)
    );
    let start = text.find("agree on all ").unwrap() + "agree on all ".len();
    let count: String = text[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let claimed = text.replacen(&format!("on all {count} "), "on all 7 ", 1);
    assert_ne!(claimed, text);
    std::fs::write(&file, &claimed).unwrap();
    let claimed_verify = receipt("mixed", &file, &["--threads=2", "--verify"]);
    let (_, err) = printed(&claimed_verify);
    assert_eq!(claimed_verify.status.code(), Some(1), "{err}");
    assert!(err.contains("- None. `tla-rs`"), "{err}");
    assert!(err.contains("on all 7 "), "{err}");
    assert!(err.contains(&format!("on all {count} ")), "{err}");
    assert!(err.contains("differs from this run"), "{err}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), claimed);
}

#[test]
fn a_failing_check_writes_no_receipt_and_names_the_failure() {
    let file = receipt_file("receipt_failing");
    std::fs::write(&file, "kept\n").unwrap();
    let output = receipt("wide", &file, &["--threads=2"]);
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{out}\n{err}");
    assert!(
        err.contains("failure: tla-rs: invariant-violation: "),
        "{err}"
    );
    assert!(err.contains("no receipt written: a check failed"), "{err}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "kept\n");
}

#[test]
fn a_control_the_checks_do_not_catch_fails_the_receipt() {
    let file = receipt_file("receipt_control");
    let control = target().join("debug/mixed_check");
    let flag = format!("--control={}", control.display());
    let output = receipt("mixed", &file, &["--threads=2", &flag]);
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{out}\n{err}");
    for mode in ["steps", "edges"] {
        let failure = format!(
            "failure: the control mixed_check in mode {mode}, held to this model, must fail \
             naming a failure: exit 0, pass"
        );
        assert!(err.contains(&failure), "{failure} in\n{err}");
    }
    assert!(!err.contains("held to its own model"), "{err}");
    assert!(!file.exists());
}

#[test]
fn the_receipt_flags_go_with_the_mode_receipt_alone() {
    let _dir = workspace();
    for args in [
        &["plain", "--receipt=x.md"][..],
        &["steps", "--verify"],
        &["edges", "--control=x"],
        &["receipt", "--max_states=10"],
    ] {
        let output = check("mixed", args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains("usage: mixed_check"), "{error}");
    }
}
