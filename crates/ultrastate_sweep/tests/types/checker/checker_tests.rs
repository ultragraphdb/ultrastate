// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run: joined, its outcome, its discoveries.

use crate::utils_tests::dgraph::DGraph;
use crate::utils_tests::linear_equation::{Guess, LinearEquation};
use crate::utils_tests::panicker::Panicker;
use crate::utils_tests::unbounded::Unbounded;
use std::sync::atomic::{AtomicUsize, Ordering};
use ultrastate_sweep::{DiscoveryClassification, Model, Path, Property, Receipt, SweepError};

#[test]
fn a_run_not_joined_has_no_outcome() {
    let checker = Unbounded.checker().max_states(1_000).spawn_bfs();
    assert_eq!(checker.outcome(), Err(SweepError::Running));
    let checker = checker.join();
    assert!(checker.is_done());
    assert!(checker.outcome().is_err_and(|e| e != SweepError::Running));
}

#[test]
fn a_dropped_run_stops() {
    // Dropping a run of a model without end must not hang.
    drop(Unbounded.checker().threads(2).spawn_dfs());
}

#[test]
pub fn a_panic_in_the_model_fails_the_outcome() {
    for checker in [
        Panicker.checker().threads(2).spawn_bfs().join(),
        Panicker.checker().threads(2).spawn_dfs().join(),
    ] {
        assert!(checker.is_done());
        assert_eq!(
            checker.outcome(),
            Err(SweepError::Panicked {
                message: "reached panic state".to_owned()
            })
        );
    }
}

#[test]
fn the_model_is_the_one_checked() {
    let checker = LinearEquation { a: 1, b: 2, c: 3 }
        .checker()
        .spawn_bfs()
        .join();
    assert_eq!(checker.model().c, 3);
}

#[test]
pub fn discoveries_are_named_and_classified() {
    let checker = DGraph::with_properties(vec![
        Property::always("below 2", |_, s| *s < 2),
        Property::sometimes("is 1", |_, s| *s == 1),
    ])
    .with_path(vec![0, 1, 2])
    .check();
    let discoveries = checker.discoveries();
    assert_eq!(discoveries.len(), 2);
    assert_eq!(discoveries["below 2"].clone().into_states(), vec![0, 1, 2]);
    assert_eq!(discoveries["is 1"].clone().into_states(), vec![0, 1]);
    assert_eq!(
        checker.discovery_classification("below 2"),
        Some(DiscoveryClassification::Counterexample)
    );
    assert_eq!(
        checker.discovery_classification("is 1"),
        Some(DiscoveryClassification::Example)
    );
    assert_eq!(checker.discovery_classification("absent"), None);
    assert_eq!(checker.discovery("absent"), None);
}

#[test]
fn a_receipt_is_available_while_running() {
    let checker = Unbounded.checker().max_states(50_000).spawn_bfs();
    let _running: Receipt = checker.receipt();
    let checker = checker.join();
    assert_eq!(checker.receipt().states(), 50_000);
}

/// A model whose initial states change after its first call: its paths do
/// not replay.
struct Shifting(AtomicUsize);

impl Model for Shifting {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        let calls = self.0.fetch_add(1, Ordering::SeqCst);
        if calls == 0 {
            vec![0]
        } else {
            Vec::new()
        }
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        if *state < 3 {
            actions.push(state + 1);
        }
    }

    fn next_state(&self, _: &u8, action: u8) -> Option<u8> {
        Some(action)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("is 2", |_, s| *s == 2)]
    }
}

#[test]
pub fn a_path_that_does_not_replay_fails_the_outcome() {
    let checker = Shifting(AtomicUsize::new(0)).checker().spawn_bfs().join();
    assert!(matches!(checker.outcome(), Err(SweepError::Replay { .. })));
    assert_eq!(checker.discovery("is 2"), None);
}

#[test]
fn a_visitor_receives_the_path_to_each_state() {
    let paths = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = std::sync::Arc::clone(&paths);
    let checker = LinearEquation { a: 1, b: 1, c: 1 }
        .checker()
        .max_states(3)
        .visitor(move |path: Path<(u8, u8), Guess>| seen.lock().unwrap().push(path.len()))
        .spawn_bfs()
        .join();
    assert!(checker.outcome().is_err());
    assert_eq!(*paths.lock().unwrap(), vec![0, 1, 1]);
}
