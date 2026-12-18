// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run's outcome, model, receipt and discoveries.

use crate::utils_tests::arrows::Arrows;
use crate::utils_tests::dials::Dials;
use crate::utils_tests::endless::Endless;
use crate::utils_tests::fuse::Fuse;
use std::sync::atomic::{AtomicBool, Ordering};
use ultrastate_sweep::{DiscoveryClassification, Model, Property, Receipt, SweepError};

#[test]
fn a_run_has_an_outcome_once_joined() {
    let running = Endless.checker().max_states(500).spawn_bfs();
    assert_eq!(running.outcome(), Err(SweepError::Running));
    let joined = running.join();
    assert!(joined.is_done());
    assert!(matches!(joined.outcome(), Err(SweepError::Bounded { .. })));
}

#[test]
fn a_run_dropped_before_its_join_ends() {
    // A run of a model without end returns from its drop.
    drop(Endless.checker().threads(3).spawn_bfs());
    drop(Endless.checker().threads(3).spawn_dfs());
}

#[test]
pub fn a_panic_in_the_model_fails_the_outcome() {
    for checker in [
        Fuse { at: 6 }.checker().threads(2).spawn_bfs().join(),
        Fuse { at: 6 }.checker().threads(2).spawn_dfs().join(),
    ] {
        assert!(checker.is_done());
        let message = "the fuse blew at 6".to_owned();
        assert_eq!(checker.outcome(), Err(SweepError::Panicked { message }));
    }
}

#[test]
fn the_model_checked_is_the_one_built() {
    let checker = Dials { goal: Some((7, 9)) }
        .checker()
        .max_states(3)
        .spawn_bfs()
        .join();
    assert_eq!(checker.model().goal, Some((7, 9)));
}

#[test]
pub fn discoveries_are_named_and_classified() {
    let checker = Arrows::new(vec![
        Property::always("under 2", |_, s| *s < 2),
        Property::sometimes("at 1", |_, s| *s == 1),
        Property::sometimes("at 7", |_, s| *s == 7),
    ])
    .walk(&[0, 1, 2])
    .check();
    let found = checker.discoveries();
    assert_eq!(
        found.keys().copied().collect::<Vec<_>>(),
        vec!["at 1", "under 2"]
    );
    assert_eq!(found["under 2"].clone().into_states(), vec![0, 1, 2]);
    assert_eq!(found["at 1"].clone().into_states(), vec![0, 1]);
    assert_eq!(checker.discovery("at 1"), Some(found["at 1"].clone()));
    assert_eq!(checker.discovery("at 7"), None);
    assert_eq!(checker.discovery("absent"), None);
    let classes = ["under 2", "at 1", "absent"].map(|name| checker.discovery_classification(name));
    let expected = [
        Some(DiscoveryClassification::Counterexample),
        Some(DiscoveryClassification::Example),
        None,
    ];
    assert_eq!(classes, expected);
}

#[test]
fn properties_of_one_name_share_the_first_discovery_of_either() {
    let checker = Arrows::new(vec![
        Property::sometimes("twin", |_, s| *s == 2),
        Property::sometimes("twin", |_, s| *s == 1),
    ])
    .walk(&[0, 1, 2])
    .check();
    assert_eq!(checker.discovery("twin").unwrap().into_states(), vec![0, 1]);
    assert_eq!(checker.discoveries().len(), 1);
}

#[test]
fn a_receipt_counts_while_the_run_goes_on_and_stays_once_joined() {
    let checker = Endless.checker().max_states(40_000).spawn_dfs();
    let _so_far: Receipt = checker.receipt();
    let checker = checker.join();
    let first = checker.receipt();
    assert_eq!(first.states(), 40_000);
    std::thread::sleep(std::time::Duration::from_millis(5));
    assert_eq!(
        checker.receipt(),
        first,
        "the elapsed time is fixed at the join"
    );
}

/// A chain 0, 1, 2, 3 whose initial state is offered only at the first call: no discovery
/// replays.
#[derive(Default)]
struct OnceOnly {
    called: AtomicBool,
}

impl Model for OnceOnly {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        if self.called.swap(true, Ordering::SeqCst) {
            Vec::new()
        } else {
            vec![0]
        }
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        actions.extend((*state < 3).then_some(state + 1));
    }

    fn next_state(&self, _: &u8, next: u8) -> Option<u8> {
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("at 2", |_, s| *s == 2)]
    }
}

#[test]
pub fn a_path_that_does_not_replay_fails_the_outcome() {
    let checker = OnceOnly::default().checker().spawn_bfs().join();
    assert!(matches!(checker.outcome(), Err(SweepError::Replay { .. })));
    assert_eq!(checker.discovery("at 2"), None);
}

/// A chain 0, 1, 2 whose initial state is offered at the first two calls only: the run's start
/// and one replay.
#[derive(Default)]
struct TwiceOnly {
    calls: std::sync::atomic::AtomicUsize,
}

impl Model for TwiceOnly {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        if self.calls.fetch_add(1, Ordering::SeqCst) < 2 {
            vec![0]
        } else {
            Vec::new()
        }
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        actions.extend((*state < 2).then_some(state + 1));
    }

    fn next_state(&self, _: &u8, next: u8) -> Option<u8> {
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("any", |_, _| true)]
    }
}

#[test]
fn a_property_with_a_discovery_is_not_tested_again() {
    // "any" holds at 0, 1 and 2; a second discovery would replay, and find no initial state.
    let checker = TwiceOnly::default().checker().spawn_bfs().join();
    assert_eq!(checker.outcome().unwrap().states(), 3);
    assert_eq!(checker.discovery("any").unwrap().into_states(), vec![0]);
}
