// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The receipt of a fixture check crate: written only when every check passes, compared by
//! `--verify` above its section "Run", and refused with a control the checks do not catch or a
//! specification other than the oracle's `Init` and `Next`.

use std::path::{Path, PathBuf};
use std::process::Output;

use super::check_workspace::{check, scratch, target};
use super::{spec, workspace};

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
        "*Compared in `tla-rs`'s own search*, on each state it expands: 496 successors generated \
         (496 distinct), 496 from `tla-rs` (496 distinct), on all 96 states, as many as \
         `ultrastate_sweep` explores of the generated cluster (496 steps, depth 7). For the \
         successors, `tla-rs` computes `Step` once on each of its 108 distinct pairs of node and \
         event.\n",
        "α's inverse gives each of the 96 reachable states back from its α",
        "- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of \
         `Node`, reachable or not, and every event of `Event`. ",
        "each of the 5 arms of `step` reads no other. `docs/PROOF_TRANSFER.md`",
        "- The analyses of the fields each arm reads, ",
        "- **Bisimulation.** ",
        "## Disagreements\n\nNone.",
        "- That the checks catch a bug: no control was run.\n",
        "- Generator: `ultrastate_codegen 0.1.0 (gen)`: ",
        "- Inputs: `sha256 ",
        "- `MixedCluster.cfg`: `",
        "- `MixedNode`: `",
        "\nThe code below the headers, by the SHA-256 of the `Content:` lines of the ",
        "## Run\n\nNot compared by `--verify`: it changes from run to run.\n\n- Threads: 1\n",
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

/// rich's configuration replaces `NodeOut` and `Kind`: its receipt names both, says that `tla-rs`
/// checked the replacement of `NodeOut`, and gives the obligations' budget.
#[test]
fn a_receipt_names_the_obligations_budget_and_each_replaced_definition() {
    let file = receipt_file("receipt_rich");
    let output = receipt("rich", &file, &["--threads=2"]);
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(0), "{out}\n{err}");
    let text = std::fs::read_to_string(&file).unwrap();
    for part in [
        "*Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of \
         200,000,000 evaluations a check, arm by arm:\n",
        "- `NodeOut` as the specification writes it, for `tla-rs`: the configuration replaces \
         it, and `tla-rs` checked the replacement. The outbox's capacity comes from the \
         specification's `NodeOut`, and the obligations check every step's outbox against it.\n",
        "- `Kind` as the specification writes it: the configuration sets `Kind <- MCKind`, which \
         the generated core and `tla-rs` both follow.\n",
        "- Obligations: `checked, budget 200000000`: ",
    ] {
        assert!(text.contains(part), "{part} in\n{text}");
    }
    let mixed = receipt_file("receipt_mixed_node_out");
    let mixed_output = receipt("mixed", &mixed, &["--threads=2"]);
    assert_eq!(
        mixed_output.status.code(),
        Some(0),
        "{:?}",
        printed(&mixed_output)
    );
    let mixed_text = std::fs::read_to_string(&mixed).unwrap();
    assert!(
        !mixed_text.contains("as the specification writes it"),
        "{mixed_text}"
    );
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

/// The `--config` flag of the cluster fixture `cfg`, in the copy the crates are generated from.
fn config_flag(cfg: &str) -> String {
    format!("--config={}", spec().join(cfg).display())
}

#[test]
fn a_specification_that_explores_other_steps_than_next_fails_the_receipt() {
    let file = receipt_file("receipt_probe");
    let output = receipt(
        "mixed",
        &file,
        &["--threads=2", &config_flag("MixedProbe.cfg")],
    );
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(1), "{out}\n{err}");
    for failure in [
        // Init's conjuncts and Spec2's action, each where it is written.
        "failure: tla-rs explored the initial predicate line 11, col 12 to line 11, col 45 of \
         module MixedCluster /\\ line 12, col 12 to line 12, col 19 of module MixedCluster and \
         the next-state relation line 9, col 18 to line 9, col 52 of module MixedProbe, not \
         `Init` and `Next`, which the other checks evaluate\n",
        // The generated cluster steps by Next.
        "failure: edges: the successors of MixedCluster {",
        "\n  only the generated cluster has <<",
    ] {
        assert!(err.contains(failure), "{failure} in\n{err}");
    }
    assert!(!err.contains("only tla-rs has"), "{err}");
    assert_eq!(err.matches("failure: ").count(), 2, "{err}");
    assert!(!file.exists());
}

#[test]
fn a_property_of_an_instances_initial_predicate_alone_states_no_refinement() {
    let file = receipt_file("receipt_refine");
    let output = receipt(
        "mixed",
        &file,
        &["--threads=2", &config_flag("MixedRefine.cfg")],
    );
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(0), "{out}\n{err}");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("- Properties: `OnlyInit`\n"), "{text}");
    assert!(text.contains("satisfies `OnlyInit`"), "{text}");
    assert!(!text.contains("refines"), "{text}");
}

#[test]
fn verify_without_a_receipt_cannot_run() {
    let file = receipt_file("receipt_missing").join("none.md");
    let output = receipt("mixed", &file, &["--threads=2", "--verify"]);
    let (out, err) = printed(&output);
    assert_eq!(output.status.code(), Some(2), "{out}\n{err}");
    assert!(
        err.contains(&format!("the receipt {}: ", file.display())),
        "{err}"
    );
}

/// The successor sets compared in `tla-rs`'s search fail the receipt on a wrong step and a wrong
/// initial state of the core, and on faults of their own: states left out, states counted twice,
/// and states kept under one key.
#[test]
fn a_fault_in_the_core_or_in_the_search_fails_the_successor_sets_of_the_receipt() {
    for (name, failures) in [
        (
            "tinybug",
            &[
                "failure: edges: the successors of TinyCluster {",
                "\n  only the generated cluster has <<(0 :> [v |-> 1, acked |-> TRUE, me |-> 0]",
                "\n  only tla-rs has <<(0 :> [v |-> 1, acked |-> FALSE, me |-> 0]",
            ][..],
        ),
        ("tinyinit", &["failure: edges: the initial states differ"]),
        (
            "mixedsearch",
            &["failure: edges: no generated state reached is <<"],
        ),
        (
            "mixedcount",
            &[
                "failure: the exploration reached 96 states, and the successors of 192 were compared",
            ],
        ),
        (
            "mixedreach",
            &[
                "failure: edges: the state MixedCluster {",
                "shares its fingerprint with another state",
            ],
        ),
    ] {
        let file = receipt_file(&format!("receipt_{name}"));
        let output = receipt(name, &file, &["--threads=2"]);
        let (out, err) = printed(&output);
        assert_eq!(output.status.code(), Some(1), "{name}: {out}\n{err}");
        for failure in failures {
            assert!(err.contains(failure), "{failure} in\n{err}");
        }
        assert!(!file.exists());
    }
}
