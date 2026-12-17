// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 fbafad495dfa35ec7e69df9d3126908005be2bbb92428df44de530ac8849e6f8

//! The runs of the checks of `raft_reads` against `tla-rs`: α, step agreement on the obligations'
//! pairs, and step agreement and equal successor sets on an exploration bounded at `BOUND`
//! states and, built with `--release`, on the complete exploration. A process of its own: the
//! oracle's model is the one model the process holds.
//!
//! A check passes when it has no failure; an invariant the exploration finds violated is not the
//! check's failure.

use raft_reads_check::{run, CheckArgs, CheckMode, CheckReport};

/// The states a bounded exploration visits.
const BOUND: usize = 1000;

/// The report of the run `args` describe, which must succeed.
fn run_checks(args: &[&str]) -> CheckReport {
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    run(&CheckArgs::parse(&args).unwrap()).unwrap()
}

/// α of each node's initial state is `InitNode`'s, and α maps the values of each type of at most
/// 2^16 values the crate builds to distinct values, each in the type's TLA+ set where the
/// specification names one, which decoding gives back.
#[test]
fn alpha_agrees_with_init_node_and_is_injective() {
    let report = run_checks(&["alpha"]);
    assert_eq!(report.mode(), CheckMode::Alpha);
    let check = report.alpha().unwrap();
    assert!(check.init_nodes_compared() > 0, "{report}");
    assert!(!check.counts().is_empty(), "{report}");
    assert!(report.passes(), "{report}");
}

/// `step` and `Step` agree on every pair of node and event the obligations admit, each checked.
#[test]
#[ignore = "repeats the obligations: run the mode obligation_steps"]
fn step_agrees_with_step_on_every_pair_the_obligations_admit() {
    let report = run_checks(&["obligation_steps"]);
    assert_eq!(report.mode(), CheckMode::ObligationSteps);
    let steps = report.obligations().unwrap();
    assert!(steps.admitted() > 0, "{report}");
    assert_eq!(steps.checked(), steps.admitted(), "{report}");
    assert_eq!(steps.agreeing(), steps.admitted(), "{report}");
    assert!(report.passes(), "{report}");
}

/// `step` and `Step` agree on every distinct pair of node and event the exploration of `report`
/// applied, each checked, and step agreement was shown every action the exploration offered.
fn steps_agree(report: &CheckReport) {
    assert_eq!(report.mode(), CheckMode::Steps);
    let (applied, checked) = report.pairs().unwrap();
    assert!(applied > 0, "{report}");
    assert_eq!(checked, applied, "{report}");
    let offered = report.receipt().unwrap().events();
    assert_eq!(report.observed(), Some(offered), "{report}");
    assert!(report.failures().is_empty(), "{report}");
}

/// The successors of every state the exploration of `report` visited are `tla-rs`'s under
/// `Next`, as sets: each state compared, the same distinct successors on each side, and no
/// failure.
fn successors_agree(report: &CheckReport) {
    assert_eq!(report.mode(), CheckMode::Edges);
    let edges = report.edges().unwrap();
    let states = report.receipt().unwrap().states();
    assert!(edges.states() > 0, "{report}");
    assert_eq!(edges.states(), states, "{report}");
    assert_eq!(
        edges.generated_distinct(),
        edges.spec_distinct(),
        "{report}"
    );
    assert!(report.failures().is_empty(), "{report}");
}

#[test]
fn step_agrees_with_step_on_every_pair_a_bounded_exploration_applies() {
    steps_agree(&run_checks(&["steps", &format!("--max_states={BOUND}")]));
}

#[test]
fn every_state_of_a_bounded_exploration_has_the_successors_of_tla_rs() {
    successors_agree(&run_checks(&["edges", &format!("--max_states={BOUND}")]));
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "explores every reachable state: run with --release"
)]
fn step_agrees_with_step_on_every_pair_the_complete_exploration_applies() {
    let report = run_checks(&["steps"]);
    assert_eq!(report.ended(), Some("complete"), "{report}");
    steps_agree(&report);
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "explores every reachable state: run with --release"
)]
fn every_reachable_state_has_the_successors_of_tla_rs() {
    let report = run_checks(&["edges"]);
    assert_eq!(report.ended(), Some("complete"), "{report}");
    successors_agree(&report);
}
