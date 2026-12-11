// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The two-phase commit example: its state counts, its properties, a
//! deliberate bug found, and its command line.

#[path = "../../examples/2pc.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod two_pc;

use two_pc::{Action, TwoPhaseSys};
use ultrastate_sweep::{DiscoveryClassification, Model, SweepError};

/// The two-phase commit of `count` resource managers.
fn sys(count: usize) -> TwoPhaseSys {
    TwoPhaseSys {
        rms: 0..count,
        commits_unprepared: false,
    }
}

#[test]
fn can_model_2pc() {
    // A very small state space, breadth first.
    let checker = sys(3).checker().spawn_bfs().join();
    assert_eq!(checker.assert_properties().unwrap().states(), 288);

    // A slightly larger one, depth first.
    let larger = sys(5).checker().spawn_dfs().join();
    assert_eq!(larger.assert_properties().unwrap().states(), 8_832);

    // The larger one again, with symmetry reduction.
    let reduced = sys(5).checker().symmetry().spawn_dfs().join();
    assert_eq!(reduced.assert_properties().unwrap().states(), 665);
}

#[test]
fn a_commit_before_every_prepare_is_found_inconsistent() {
    let buggy = TwoPhaseSys {
        commits_unprepared: true,
        ..sys(3)
    };
    let checker = buggy.checker().spawn_bfs().join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Discovered {
            property: "consistent",
            classification: DiscoveryClassification::Counterexample,
            ..
        })
    ));
    // The shortest: a commit, an abort and the commit received.
    let shortest = [
        Action::TmCommit,
        Action::RmChooseToAbort(0),
        Action::RmRcvCommitMsg(1),
    ];
    let found = checker.discovery("consistent").unwrap();
    assert_eq!(found.into_actions(), shortest);
    checker.assert_discovery("consistent", &shortest).unwrap();
}

#[test]
fn runs_from_the_command_line() {
    two_pc::run(&["check".to_owned(), "2".to_owned()]);
    two_pc::run(&["check-sym".to_owned(), "2".to_owned()]);
    two_pc::run(&[]);
}
