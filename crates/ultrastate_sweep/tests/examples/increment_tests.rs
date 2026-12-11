// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The increment example: the counts its documentation gives, the race it
//! finds, and its command line.

#[path = "../../examples/increment.rs"]
#[expect(dead_code, reason = "the example's entry point runs as a binary")]
mod increment;

use increment::{Action, State};
use ultrastate_sweep::{DiscoveryClassification, Model, SweepError};

#[test]
fn two_threads_have_13_states_and_8_classes() {
    let checker = State::new(2).checker().spawn_bfs().join();
    assert_eq!(checker.outcome().unwrap().states(), 13);
    let reduced_checker = State::new(2).checker().symmetry().spawn_dfs().join();
    assert_eq!(reduced_checker.outcome().unwrap().states(), 8);
}

#[test]
fn finds_the_lost_update() {
    let checker = State::new(2).checker().spawn_bfs().join();
    assert!(matches!(
        checker.assert_properties(),
        Err(SweepError::Discovered {
            property: "fin",
            classification: DiscoveryClassification::Counterexample,
            ..
        })
    ));
    checker
        .assert_discovery(
            "fin",
            &[
                Action::Read(1),
                Action::Read(0),
                Action::Write(1),
                Action::Write(0),
            ],
        )
        .unwrap();
}

#[test]
fn runs_from_the_command_line() {
    increment::run(&["check".to_owned(), "2".to_owned()]);
    increment::run(&["check-sym".to_owned(), "2".to_owned()]);
    increment::run(&[]);
}
