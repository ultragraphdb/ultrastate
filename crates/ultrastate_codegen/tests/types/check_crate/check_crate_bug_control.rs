// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bug control of the Synod example: the priest generated from `MCSynodClusterBuggy.cfg`,
//! whose `Buggy = TRUE` lets a priest vote in a ballot below the one he promised, and held to
//! `MCSynodCluster.cfg`, whose `Buggy = FALSE` does not. Step agreement and the successor sets,
//! each bounded at 20,000 states, fail on it; held to its own model, both pass. The crates are
//! generated into a scratch folder and built optimized, so the tests run in release only;
//! `make check-synod-bug` runs them.

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_tla::SpecPaths;

use super::check_workspace::{
    build_release, check_release, generate, line, number, repo, spec_scratch, write_workspace,
};

/// The crate the control generates; its check crate is `paxos_bug_check`.
const NAME: &str = "paxos_bug";

/// The copy of the Synod example's specification folder the control is generated from, and
/// the workspace of `paxos_bug` and its check crate, generated as the committed `paxos_single`
/// is, from `MCSynodClusterBuggy.cfg`, and built optimized once.
fn control() -> &'static (PathBuf, PathBuf) {
    static DIRS: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();
    DIRS.get_or_init(|| {
        let synod = SpecPaths::read(&repo().join("examples/paxos/paxos_single")).unwrap();
        let (spec, dir) = spec_scratch("synod_bug_control", synod.spec());
        let bug = "config/MCSynodClusterBuggy.cfg";
        generate(&spec, &dir, bug, NAME, &["--multiple_out_files"]);
        write_workspace(&dir, &[NAME]);
        build_release(&dir);
        (spec, dir)
    })
}

/// The report of the control's check binary in `mode`, held to the model `config` of the
/// specification folder, on one thread and bounded at 20,000 states, and its exit code.
fn held_to(config: &str, mode: &str) -> (String, Option<i32>) {
    let (spec, _dir) = control();
    let model = format!("--config={}", spec.join("config").join(config).display());
    let args = [mode, "--threads=1", "--max_states=20000", &model];
    let output = check_release(NAME, &args);
    (
        String::from_utf8(output.stdout).unwrap(),
        output.status.code(),
    )
}

/// Step agreement fails on the first disagreement: priest 0, who promised ballot 1 and voted in
/// none, takes the `BeginBallot` of ballot 0. The generated priest votes, `Step` does not.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "builds the Synod check crate optimized and explores 20,000 states: run with --release"
)]
fn the_buggy_synod_priest_fails_step_agreement_voting_below_his_promise() {
    let (printed, code) = held_to("MCSynodCluster.cfg", "steps");
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert_eq!(line(&printed, "failure"), "step and Step disagree");
    let node = "Node { me: 0, outcome: -1, last_tried: 0, prev_bal: -1, prev_dec: -1, next_bal: \
                1, status: Polling, prev_votes: [VoteSlot { got: true, bal: -1, dec: -1 }, \
                VoteSlot { got: true, bal: -1, dec: -1 }, VoteSlot { got: false, bal: -1, dec: \
                -1 }], quorum: 3, voters: 0, decree: 0 }";
    assert_eq!(line(&printed, "  node"), node);
    assert_eq!(
        line(&printed, "  event"),
        "BeginBallot { to: 0, b: 0, d: 0 }"
    );
    let voted = "[node |-> [prevBal |-> 0, prevDec |-> 0, outcome |-> -1, nextBal |-> 1, me |-> 0,";
    let refused =
        "[node |-> [prevBal |-> -1, prevDec |-> -1, outcome |-> -1, nextBal |-> 1, me |-> 0,";
    assert!(
        line(&printed, "  generated").starts_with(voted),
        "{printed}"
    );
    assert!(line(&printed, "  tla-rs").starts_with(refused), "{printed}");
}

/// The successor sets differ within the first 20,000 states, at a state where priest 0 holds
/// that `BeginBallot`: the generated cluster has one successor more, the one where he voted.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "builds the Synod check crate optimized and explores 20,000 states: run with --release"
)]
fn the_buggy_synod_cluster_has_a_successor_tla_rs_lacks_within_20000_states() {
    let (printed, code) = held_to("MCSynodCluster.cfg", "edges");
    assert_eq!(code, Some(1), "{printed}");
    assert_eq!(line(&printed, "verdict"), "fail");
    assert_eq!(number(&printed, "max states"), 20_000);
    assert!(number(&printed, "states compared") < 20_000, "{printed}");
    let state = "the successors of SynodCluster { nodes: [Node { me: 0, outcome: -1, last_tried: \
                 0, prev_bal: -1, prev_dec: -1, next_bal: 1,";
    assert!(line(&printed, "failure").starts_with(state), "{printed}");
    assert!(
        printed.contains("[to |-> 0, tag |-> \"BeginBallot\", b |-> 0, d |-> 0]"),
        "{printed}"
    );
    let extra = printed
        .lines()
        .find_map(|l| l.strip_prefix("  only the generated cluster has "))
        .unwrap_or_else(|| panic!("no extra successor in\n{printed}"));
    assert!(
        extra.starts_with("<<(0 :> [prevBal |-> 0, prevDec |-> 0,"),
        "{extra}"
    );
    assert!(
        extra.ends_with("(0 :> {<<0, 0>>} @@ 1 :> {} @@ 2 :> {})>>"),
        "{extra}"
    );
    assert!(!printed.contains("only tla-rs has"), "{printed}");
    assert_eq!(
        number(&printed, "edges generated"),
        number(&printed, "edges tla-rs") + 1
    );
    assert_eq!(printed.matches("failure:").count(), 1, "{printed}");
}

/// Held to its own model, the buggy priest passes both checks within the bound: the failures
/// above come from the model it is held to.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "builds the Synod check crate optimized and explores 20,000 states: run with --release"
)]
fn the_buggy_synod_priest_held_to_its_own_model_passes_both_checks() {
    for mode in ["steps", "edges"] {
        let (printed, code) = held_to("MCSynodClusterBuggy.cfg", mode);
        assert_eq!(code, Some(0), "{printed}");
        assert_eq!(line(&printed, "verdict"), "pass");
        assert_eq!(line(&printed, "ended"), "at the bound of 20000 states");
    }
}
