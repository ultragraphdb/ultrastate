// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check crate of a single state machine, a table of deadlines without a cluster: built with
//! cargo and run in every mode against `tla-rs`, and failing on a bug planted in the core. A
//! process of its own: it builds the workspace outside the repository's, once.
#![cfg(test)]

#[expect(
    dead_code,
    reason = "this target builds one machine and no cluster fixture"
)]
#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use check_workspace::{
    build, check, generate, line, number, refused_list, repo, scratch, spec_scratch, succeeded,
    target, write_workspace,
};

/// The reachable states of the table at three slots and times 0..3, as `tla-rs` counts them too.
const STATES: usize = 422;

/// The folder of the machine fixtures.
fn fixtures() -> PathBuf {
    repo().join("crates/ultrastate_codegen/tests/fixtures/machines")
}

/// The copy of the machine fixtures, and the workspace of `table` and of `stale`, whose `Set`
/// leaves the cached deadline marked current, both with their check crates.
fn workspace() -> &'static (PathBuf, PathBuf) {
    static DIRS: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();
    DIRS.get_or_init(|| {
        let (spec, dir) = spec_scratch("check_machine", &fixtures());
        generate(&spec, &dir, "Table.cfg", "table", &[]);
        generate(&spec, &dir, "Table.cfg", "stale", &["--multiple_out_files"]);
        plant(&dir.join("stale/src/step/set.rs"));
        write_workspace(&dir, &["table", "stale"]);
        build(&dir);
        (spec, dir)
    })
}

/// Lets the arm `Set` of the core file `file` leave `fresh` as it was.
fn plant(file: &Path) {
    let text = std::fs::read_to_string(file).unwrap();
    let start = text.find("fn step_set(").unwrap();
    let (before, arm) = text.split_at(start);
    let changed = arm.replacen("r.fresh = false;", "", 1);
    assert_ne!(changed, arm);
    std::fs::write(file, before.to_owned() + &changed).unwrap();
}

/// The report the check binary of `name` printed for `args`, and its exit code.
fn report(name: &str, args: &[&str]) -> (String, Option<i32>) {
    let _dirs = workspace();
    let output = check(name, args);
    (
        String::from_utf8(output.stdout).unwrap(),
        output.status.code(),
    )
}

#[test]
fn each_mode_explores_the_machine_and_passes() {
    for mode in ["plain", "steps", "edges"] {
        let (printed, code) = report("table", &[mode, "--threads=2"]);
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "ended"), "complete");
        assert_eq!(line(&printed, "verdict"), "pass");
        assert_eq!(number(&printed, "states"), STATES, "{printed}");
    }
    let (steps, _) = report("table", &["steps"]);
    let applied = number(&steps, "pairs applied");
    assert_eq!(applied, STATES * 24, "each of the 24 events in each state");
    assert_eq!(number(&steps, "pairs checked"), applied);
    let (edges, _) = report("table", &["edges"]);
    assert_eq!(number(&edges, "states compared"), STATES);
    assert_eq!(
        number(&edges, "edges generated distinct"),
        number(&edges, "edges tla-rs distinct")
    );
}

#[test]
fn the_modes_without_an_exploration_pass() {
    let (steps, code) = report("table", &["obligation_steps", "--threads=2"]);
    assert_eq!(code, Some(0), "{steps}");
    let (alpha, alpha_code) = report("table", &["alpha"]);
    assert_eq!(alpha_code, Some(0), "{alpha}");
    assert_eq!(number(&alpha, "init nodes"), 1);
    assert!(!alpha.contains("skipped TableMachine"), "{alpha}");
}

#[test]
fn a_step_that_differs_fails_each_check_of_steps() {
    for mode in ["steps", "edges", "obligation_steps"] {
        let (printed, code) = report("stale", &[mode, "--threads=2"]);
        assert_eq!(code, Some(1), "{mode}: {printed}");
        assert_eq!(line(&printed, "verdict"), "fail");
    }
}

#[test]
fn the_receipt_names_the_machine_and_verifies() {
    let _dirs = workspace();
    let file = scratch("receipt_machine").join("table.receipt.md");
    let to = format!("--receipt={}", file.display());
    let list = format!("--refused={}", refused_list().display());
    let args = ["receipt", to.as_str(), list.as_str(), "--threads=2"];
    succeeded(&check("table", &args), "receipt");
    let text = std::fs::read_to_string(&file).unwrap();
    for part in [
        "- Configuration: `Table.cfg`, root module `Table`\n",
        "- Machine: `VARIABLE node`, `TypeOK == node \\in Node`, `Init == node = InitNode`, `Next \
         == \\E e \\in Event : node' = Step(node, e).node`\n",
        "- Invariants: `TypeOK`\n",
        "every reachable state of the generated machine",
        "α of `init_node()` is `InitNode`.",
        "- Module `Table.tla`: ",
    ] {
        assert!(text.contains(part), "{part} in\n{text}");
    }
    assert!(!text.contains("cluster"), "{text}");
    assert!(!text.contains("TableMachine.tla"), "{text}");
    let verified = check("table", &[&args[..], &["--verify"]].concat());
    succeeded(&verified, "receipt --verify");
}

#[test]
fn the_generated_tests_of_the_check_crate_pass() {
    let (_, dir) = workspace();
    let output = Command::new(env!("CARGO"))
        .args(["test", "--offline", "-p", "table_check"])
        .args(["--", "--include-ignored"])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap();
    succeeded(&output, "cargo test");
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(printed.contains("6 passed; 0 failed"), "{printed}");
}

#[test]
fn a_machine_with_too_many_events_is_refused() {
    let out = scratch("machine_crowd");
    let output = Command::new(env!("CARGO_BIN_EXE_gen"))
        .args(["--check_crate", "--folder_out_name=crowd"])
        .arg(fixtures())
        .arg(fixtures().join("Crowd.cfg"))
        .arg(&out)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!out.join("crowd_check").exists());
    let error = String::from_utf8(output.stderr).unwrap();
    let part = "a check crate of Crowd.tla, whose events are more than 2^16";
    assert!(error.contains(part), "{error}");
}
