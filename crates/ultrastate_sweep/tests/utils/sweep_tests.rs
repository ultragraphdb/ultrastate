// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The order of a sweep, its discoveries, symmetry reduction, and a panic
//! on one of several threads.

use crate::utils_tests::linear_equation::{Guess, LinearEquation};
use ultrastate_sweep::{Model, Property, SweepError};

#[test]
fn bfs_keeps_the_shortest_discovery_and_visits_every_state() {
    let checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .spawn_bfs()
        .join();
    let receipt = checker.assert_properties().unwrap();
    assert_eq!(receipt.states(), 256 * 256);
    // (2*2 + 10*1) % 256 == 14
    assert_eq!(
        checker.discovery("solvable").unwrap().into_actions(),
        vec![Guess::IncreaseX, Guess::IncreaseX, Guess::IncreaseY]
    );
    // (2*0 + 10*27) % 256 == 14
    checker
        .assert_discovery("solvable", &[Guess::IncreaseY; 27])
        .unwrap();
}

#[test]
fn dfs_keeps_its_first_discovery_and_visits_every_state() {
    let checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .spawn_dfs()
        .join();
    let receipt = checker.assert_properties().unwrap();
    assert_eq!(receipt.states(), 256 * 256);
    assert_eq!(
        checker.discovery("solvable").unwrap().into_actions(),
        vec![Guess::IncreaseY; 27]
    );
    checker
        .assert_discovery(
            "solvable",
            &[Guess::IncreaseX, Guess::IncreaseY, Guess::IncreaseX],
        )
        .unwrap();
}

#[test]
fn bfs_and_dfs_complete_by_enumerating_all_states() {
    for checker in [
        LinearEquation { a: 2, b: 4, c: 7 }
            .checker()
            .spawn_bfs()
            .join(),
        LinearEquation { a: 2, b: 4, c: 7 }
            .checker()
            .spawn_dfs()
            .join(),
    ] {
        assert!(checker.is_done());
        checker.assert_no_discovery("solvable").unwrap();
        assert_eq!(checker.outcome().unwrap().states(), 256 * 256);
    }
}

/// A count that each step adds 1 or 2 to, below 40.
#[derive(Clone)]
struct Steps;

impl Model for Steps {
    type State = u32;
    type Action = u32;

    fn init_states(&self) -> Vec<u32> {
        vec![0]
    }

    fn actions(&self, _: &u32, actions: &mut Vec<u32>) {
        actions.extend([1, 2]);
    }

    fn next_state(&self, last: &u32, add: u32) -> Option<u32> {
        Some(last + add)
    }

    fn within_boundary(&self, state: &u32) -> bool {
        *state < 40
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("below 4", |_, s| *s < 4),
            Property::sometimes("at least 5", |_, s| *s >= 5),
        ]
    }
}

#[test]
fn one_thread_keeps_the_shortest_path_to_each_discovery() {
    let checker = Steps.checker().spawn_bfs().join();
    let broken = checker.discovery("below 4").unwrap().into_actions();
    assert_eq!(broken, vec![2, 2], "4 is 2 + 2");
    let reached = checker.discovery("at least 5").unwrap().into_actions();
    assert_eq!(reached.len(), 3, "5 takes three steps: {reached:?}");
}

#[test]
fn several_threads_visit_the_same_states() {
    let checker = LinearEquation { a: 2, b: 4, c: 7 }
        .checker()
        .threads(4)
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 256 * 256);
    let dfs = LinearEquation { a: 2, b: 4, c: 7 }
        .checker()
        .threads(4)
        .spawn_dfs()
        .join();
    assert_eq!(dfs.outcome().unwrap().states(), 256 * 256);
}

#[test]
pub fn a_panic_on_a_thread_that_shares_the_frontier_ends_the_run() {
    // Every thread but the first panics at its first expansion, which it makes
    // only once the first shares its frontier. The threads left must stop,
    // or the first would wait for ever on the thread that panicked.
    let checker = LinearEquation { a: 2, b: 4, c: 7 }
        .checker()
        .threads(4)
        .observer(|_: &(u8, u8), _: &[Guess]| {
            assert_eq!(
                std::thread::current().name(),
                Some("sweep-0"),
                "an expansion on another thread"
            );
        })
        .spawn_bfs()
        .join();
    match checker.outcome() {
        Err(SweepError::Panicked { message }) => {
            assert!(
                message.contains("an expansion on another thread"),
                "{message}"
            );
        }
        other => panic!("expected a panic, got {other:?}"),
    }
}
