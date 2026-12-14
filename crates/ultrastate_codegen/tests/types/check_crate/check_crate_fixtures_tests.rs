// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check crates generated from the cluster fixtures, built with cargo and run to the end
//! against `tla-rs`: step agreement on every distinct pair the exploration applies and equal
//! successor sets on every state, and both failing on a bug in the generated step. A process of
//! its own: it builds a workspace outside the repository's, once.
#![cfg(test)]

#[path = "../../utils_tests/check_workspace.rs"]
mod check_workspace;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use check_workspace::{build, check, generate, line, number, scratch, write_workspace};

/// The workspace of `tiny`, `wide` and `tinybug`, generated and built once. `tinybug` is `tiny`
/// with a bug in its generated step: from the count 0, `Bump` also flips `acked`.
fn workspace() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = scratch("check_fixtures");
        generate(&dir, "TinyCluster.cfg", "tiny", &[]);
        generate(&dir, "WideCluster.cfg", "wide", &["--multiple_out_files"]);
        generate(&dir, "TinyCluster.cfg", "tinybug", &[]);
        let lib = dir.join("tinybug/src/lib.rs");
        let text = std::fs::read_to_string(&lib).unwrap();
        let bug = text.replacen(
            "r.v = narrow(1);",
            "r.v = narrow(1);\n            r.acked = !r.acked;",
            1,
        );
        assert_ne!(bug, text);
        std::fs::write(&lib, bug).unwrap();
        write_workspace(&dir, &["tiny", "wide", "tinybug"]);
        build(&dir);
        dir
    })
}

/// The report the check binary of `name` printed for `args`, and its exit code.
fn report(name: &str, args: &[&str]) -> (String, Option<i32>) {
    let _dir = workspace();
    let output = check(name, args);
    let printed = String::from_utf8(output.stdout).unwrap();
    (printed, output.status.code())
}

/// `printed`, the report of a complete run of `name`, found no disagreement and the invariants
/// violated that the fixture violates: tiny's `Agreed` is false in some states, which fails the
/// run.
fn agrees(name: &str, printed: &str, code: Option<i32>) {
    assert_eq!(line(printed, "ended"), "complete");
    assert!(!printed.contains("failure:"), "{printed}");
    let (violated, verdict, exit) = if name == "tiny" {
        ("Agreed", "fail", 1)
    } else {
        ("none", "pass", 0)
    };
    assert_eq!(line(printed, "violated"), violated);
    assert_eq!(line(printed, "verdict"), verdict);
    assert_eq!(code, Some(exit));
}

#[test]
fn the_fixture_clusters_explore_to_the_counts_of_tla_rs() {
    for (name, states, steps) in [("tiny", 612, 2340), ("wide", 1835, 6633)] {
        let (printed, code) = report(name, &["plain", "--threads=2"]);
        agrees(name, &printed, code);
        assert_eq!(number(&printed, "states"), states);
        assert_eq!(number(&printed, "steps"), steps);
    }
}

#[test]
fn every_pair_the_fixture_explorations_apply_agrees_with_step() {
    for name in ["tiny", "wide"] {
        let (printed, code) = report(name, &["steps", "--threads=3"]);
        agrees(name, &printed, code);
        let applied = number(&printed, "pairs applied");
        assert!(applied > 0);
        assert_eq!(number(&printed, "pairs checked"), applied);
    }
}

/// Each state's successors are `tla-rs`'s as sets. The steps of distinct actions may lead to
/// the same successor; `tla-rs` generates a step once for each disjunct of the change guard that
/// holds, 120 of tiny's 2,340 steps twice and none of wide's.
#[test]
fn every_fixture_state_has_the_successors_of_tla_rs() {
    for (name, states, counts) in [
        ("tiny", 612, [2340, 2148, 2460, 2148]),
        ("wide", 1835, [6633, 5052, 6633, 5052]),
    ] {
        let (printed, code) = report(name, &["edges", "--threads=3"]);
        agrees(name, &printed, code);
        assert_eq!(number(&printed, "states compared"), states);
        let keys = [
            "edges generated",
            "edges generated distinct",
            "edges tla-rs",
            "edges tla-rs distinct",
        ];
        assert_eq!(keys.map(|k| number(&printed, k)), counts, "{printed}");
        assert_eq!(number(&printed, "steps"), counts[0]);
    }
}

#[test]
fn a_bug_in_the_generated_step_fails_step_agreement_naming_both_results() {
    let (printed, code) = report("tinybug", &["steps", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    let failure = line(&printed, "failure");
    assert_eq!(failure, "step and Step disagree");
    for part in ["node: Node {", "event: Bump", "generated: [", "tla-rs: ["] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
}

#[test]
fn a_bug_in_the_generated_step_fails_the_successor_sets_naming_each_side() {
    let (printed, code) = report("tinybug", &["edges", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert!(line(&printed, "failure").starts_with("the successors of TinyCluster {"));
    for part in ["only the generated cluster has <<", "only tla-rs has <<"] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
}

#[test]
fn a_bound_ends_the_run_and_the_report_says_so() {
    let (printed, code) = report("wide", &["steps", "--threads=1", "--max_states=10"]);
    assert_eq!(code, Some(0), "{printed}");
    assert_eq!(line(&printed, "max states"), "10");
    assert_eq!(line(&printed, "ended"), "at the bound of 10 states");
    assert_eq!(number(&printed, "states"), 10);
}

#[test]
fn a_wrong_command_line_is_refused() {
    for args in [
        &[][..],
        &["sideways"],
        &["plain", "--threads=0"],
        &["plain", "--x"],
    ] {
        let _dir = workspace();
        let output = check("tiny", args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("usage: tiny_check"), "{error}");
    }
}

#[test]
fn another_model_is_refused_and_the_receipt_is_written() {
    let receipt = scratch("check_receipt").join("receipt.txt");
    let to = format!("--receipt={}", receipt.display());
    let (printed, code) = report("wide", &["plain", "--threads=1", &to]);
    assert_eq!(code, Some(0));
    assert_eq!(std::fs::read_to_string(&receipt).unwrap(), printed);
    let config = check_workspace::repo()
        .join("crates/ultrastate_codegen/tests/fixtures/clusters/WideCluster.cfg");
    let model = format!("--config={}", config.display());
    let output = check("tiny", &["steps", &model]);
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("the model's variables are nodes, net, seen"),
        "{error}"
    );
}
