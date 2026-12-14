// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixture check crates on equal successor sets: the initial states and each state's
//! successors against `tla-rs`'s, failing on a bug planted in the generated init or step and on
//! a state or initial states the oracle cannot evaluate.

use super::check_workspace::{check, line, number, repo, scratch};
use super::{agrees, report, workspace};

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

/// The failure names the state, its α and the successor only each side has: from the count 0,
/// tinybug's `Bump` also flips `acked`.
#[test]
fn a_bug_in_the_generated_step_fails_the_successor_sets_naming_each_side() {
    let (printed, code) = report("tinybug", &["edges", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert!(line(&printed, "failure").starts_with("the successors of TinyCluster {"));
    for part in [
        "\n    as <<",
        "\n  differ\n",
        "\n  only the generated cluster has <<(0 :> [v |-> 1, acked |-> TRUE, me |-> 0]",
        "\n  only tla-rs has <<(0 :> [v |-> 1, acked |-> FALSE, me |-> 0]",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
    assert_eq!(printed.matches("failure:").count(), 1, "{printed}");
}

/// tinyinit's `init` starts each node with the other's id: the initial states differ, each side
/// has the one the other lacks, and no successor is compared after.
#[test]
fn a_bug_in_the_generated_init_fails_the_successor_sets_at_the_initial_states() {
    let (printed, code) = report("tinyinit", &["edges", "--threads=1"]);
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert_eq!(line(&printed, "failure"), "the initial states differ");
    for part in [
        "\n  only the generated cluster has <<(0 :> [v |-> 0, acked |-> FALSE, me |-> 1] @@ 1 :> \
         [v |-> 0, acked |-> FALSE, me |-> 0]), {}, (0 :> {} @@ 1 :> {})>>",
        "\n  only tla-rs has <<(0 :> [v |-> 0, acked |-> FALSE, me |-> 0] @@ 1 :> [v |-> 0, \
         acked |-> FALSE, me |-> 1]), {}, (0 :> {} @@ 1 :> {})>>",
    ] {
        assert!(printed.contains(part), "{part} in\n{printed}");
    }
    assert_eq!(number(&printed, "states compared"), 0, "{printed}");
}

/// tiny held to a copy of its cluster whose `Next` selects a field no message has: the oracle
/// fails on the first state with a message, and the run fails, naming the state.
#[test]
fn a_state_the_oracle_cannot_evaluate_next_on_fails_the_successor_sets() {
    let printed = edges_against_broken_tiny("check_oracle_error", "m.to = p", "m.nope = p");
    let failure = line(&printed, "failure");
    assert!(
        failure.starts_with("the oracle failed on the state TinyCluster {"),
        "{printed}"
    );
    assert!(failure.contains("Next does not evaluate on"), "{printed}");
    assert!(printed.contains("nonexistent field \"nope\""), "{printed}");
}

/// tiny held to a copy of its cluster whose `Init` selects a field no node has: the oracle fails
/// on the initial states, the run fails naming them, and no successor is compared after.
#[test]
fn initial_states_the_oracle_cannot_evaluate_fail_the_successor_sets() {
    let printed = edges_against_broken_tiny(
        "check_oracle_init_error",
        "|-> InitNode(p)]",
        "|-> InitNode(p).nope]",
    );
    let failure = line(&printed, "failure");
    assert!(
        failure.starts_with("the oracle failed on the initial states:"),
        "{printed}"
    );
    assert!(failure.contains("Init"), "{printed}");
    assert!(printed.contains("nonexistent field \"nope\""), "{printed}");
    assert_eq!(number(&printed, "states compared"), 0, "{printed}");
    assert_eq!(printed.matches("failure:").count(), 1, "{printed}");
}

/// Runs tiny's check crate in `edges` mode against a copy of its cluster spec with `from`
/// replaced by `to` once, and returns the printed report of the run, which must fail.
fn edges_against_broken_tiny(dir: &str, from: &str, to: &str) -> String {
    let spec = scratch(dir);
    let fixtures = repo().join("crates/ultrastate_codegen/tests/fixtures/clusters");
    for file in ["TinyNode.tla", "TinyCluster.cfg"] {
        let _bytes: u64 = std::fs::copy(fixtures.join(file), spec.join(file)).unwrap();
    }
    let cluster = std::fs::read_to_string(fixtures.join("TinyCluster.tla")).unwrap();
    let broken = cluster.replacen(from, to, 1);
    assert_ne!(broken, cluster, "{from} in TinyCluster.tla");
    std::fs::write(spec.join("TinyCluster.tla"), broken).unwrap();
    let _dir = workspace();
    let config = format!("--config={}", spec.join("TinyCluster.cfg").display());
    let output = check("tiny", &["edges", "--threads=1", &config]);
    let printed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    printed
}
