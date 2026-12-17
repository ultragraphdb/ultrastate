// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The observer of expansions: each state expanded once, with the actions the checker applies,
//! on one thread and on several, and none at the depth bound.

use crate::utils_tests::grid::{Grid, Move};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use ultrastate_sweep::{Bound, ExpansionObserver, Model, NoObserver, SweepError};

/// The states a run expanded, each with the times it was expanded and the actions it offered.
type Seen = Arc<Mutex<HashMap<(u8, u8), (usize, Vec<Move>)>>>;

/// An observer of the grid's expansions.
trait GridObserver: Fn(&(u8, u8), &[Move]) + Send + Sync + 'static {}

impl<F: Fn(&(u8, u8), &[Move]) + Send + Sync + 'static> GridObserver for F {}

/// An observer that records what it is shown, and a handle to the record.
fn recorder() -> (impl GridObserver, Seen) {
    let seen: Seen = Arc::default();
    let record = Arc::clone(&seen);
    let observer = move |state: &(u8, u8), actions: &[Move]| {
        let mut states = record.lock().unwrap();
        let entry = states.entry(*state).or_insert((0, Vec::new()));
        entry.0 += 1;
        entry.1 = actions.to_vec();
    };
    (observer, seen)
}

#[test]
fn each_state_is_expanded_once_with_its_actions() {
    for threads in [1, 3] {
        let (observer, seen) = recorder();
        let checker = Grid { side: 4 }
            .checker()
            .threads(threads)
            .observer(observer)
            .spawn_bfs()
            .join();
        let receipt = checker.outcome().unwrap();
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), receipt.states());
        assert_eq!(seen.len(), 25);
        for (state, (times, actions)) in seen.iter() {
            assert_eq!(*times, 1, "{state:?}");
            assert_eq!(actions, &[Move::Right, Move::Up, Move::Wait], "{state:?}");
        }
        let offered: usize = seen.values().map(|(_, actions)| actions.len()).sum();
        assert_eq!(offered, receipt.events());
    }
}

#[test]
pub fn a_run_that_shows_its_observer_only_some_of_the_states_fails() {
    for bound in 1..=9 {
        let (observer, seen) = recorder();
        let checker = Grid { side: 2 }
            .checker()
            .max_states(bound)
            .observer(observer)
            .spawn_bfs()
            .join();
        let seen = seen.lock().unwrap();
        let offered: usize = seen.values().map(|(_, actions)| actions.len()).sum();
        assert!(seen.len() <= bound, "bound {bound}");
        match checker.outcome() {
            Ok(receipt) => {
                assert_eq!((bound, seen.len(), offered), (9, 9, 27));
                assert_eq!((receipt.states(), receipt.events()), (9, 27));
            }
            Err(SweepError::Bounded {
                bound: Bound::States(named),
                ..
            }) => assert!(named == bound && bound < 9, "bound {bound}"),
            other => panic!("bound {bound}: {other:?}"),
        }
    }
}

#[test]
fn a_state_at_the_depth_bound_is_not_expanded() {
    let (observer, seen) = recorder();
    let checker = Grid { side: 4 }
        .checker()
        .max_depth(2)
        .observer(observer)
        .spawn_dfs()
        .join();
    let receipt = checker.receipt();
    let seen = seen.lock().unwrap();
    // The 6 states of depths 0 to 2 are visited; only the 3 above depth 2 are expanded.
    assert_eq!(receipt.states(), 6);
    let mut expanded: Vec<(u8, u8)> = seen.keys().copied().collect();
    expanded.sort_unstable();
    assert_eq!(expanded, [(0, 0), (0, 1), (1, 0)]);
}

#[test]
fn an_observer_and_a_visitor_are_both_called() {
    let (observer, seen) = recorder();
    let (visitor, visited) = ultrastate_sweep::StateRecorder::new_with_accessor();
    let _checker = Grid { side: 1 }
        .checker()
        .observer(observer)
        .visitor(visitor)
        .spawn_bfs()
        .join();
    assert_eq!(visited().len(), 4);
    assert_eq!(seen.lock().unwrap().len(), 4);
}

#[test]
fn no_observer_does_nothing() {
    let grid = Grid { side: 1 };
    NoObserver::default().expanded(&grid, &(0, 0), &[Move::Right]);
    let receipt = grid
        .checker()
        .observer(NoObserver::default())
        .spawn_bfs()
        .join();
    assert_eq!(receipt.outcome().unwrap().states(), 4);
}
