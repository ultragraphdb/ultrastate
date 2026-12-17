// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run ends only when its frontier is empty, or at a bound it names; it
//! counts the states visited, the events offered and the steps taken.

use crate::utils_tests::dgraph::DGraph;
use crate::utils_tests::grid::Grid;
use crate::utils_tests::linear_equation::LinearEquation;
use crate::utils_tests::unbounded::Unbounded;
use std::time::Duration;
use ultrastate_sweep::{Bound, Checker, Model, Property, Receipt, SweepError};

/// The counts of `checker`'s run, which must have visited every state.
fn counts<M: Model>(checker: &Checker<M>) -> (usize, usize, usize, usize)
where
    M::State: std::hash::Hash + Clone,
    M::Action: Clone,
{
    let receipt = checker.outcome().unwrap();
    (
        receipt.states(),
        receipt.events(),
        receipt.steps(),
        receipt.depth(),
    )
}

#[test]
fn an_early_sometimes_example_does_not_end_the_run() {
    // "one step right" holds in the second state visited; the grid has 9.
    for checker in [
        Grid { side: 2 }.checker().spawn_bfs().join(),
        Grid { side: 2 }.checker().spawn_dfs().join(),
        Grid { side: 2 }.checker().threads(3).spawn_bfs().join(),
    ] {
        assert_eq!(checker.discovery("one step right").unwrap().len(), 1);
        assert_eq!(checker.assert_properties().unwrap().states(), 9);
    }
}

#[test]
fn a_model_of_sometimes_properties_only_is_explored_to_the_end() {
    // Stateright ended this run once "is 1" had its example.
    let model = DGraph::with_property(Property::sometimes("is 1", |_, s| *s == 1))
        .with_path(vec![0, 1, 2, 3, 4]);
    let checker = model.check();
    assert_eq!(checker.discovery("is 1").unwrap().into_states(), vec![0, 1]);
    assert_eq!(counts(&checker), (5, 4, 4, 4));
}

#[test]
fn a_model_without_properties_is_explored_to_the_end() {
    // Stateright visited the initial states alone: with nothing awaiting a
    // discovery, it expanded no state.
    let checker = DGraph::with_properties(Vec::new())
        .with_path(vec![0, 1, 2])
        .with_path(vec![0, 3])
        .check();
    assert_eq!(counts(&checker), (4, 3, 3, 2));
}

#[test]
fn the_linear_equation_is_explored_to_the_end_after_its_example() {
    let checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .spawn_bfs()
        .join();
    assert!(checker.discovery("solvable").is_some());
    assert_eq!(counts(&checker), (65_536, 131_072, 131_072, 510));
}

#[test]
fn the_counts_equal_those_counted_by_hand() {
    // Side n: (n + 1)² states, 3 events each, 2 n (n + 1) steps, depth 2 n.
    for side in [0, 1, 2, 3] {
        let n = usize::from(side);
        let expected = (
            (n + 1) * (n + 1),
            3 * (n + 1) * (n + 1),
            2 * n * (n + 1),
            2 * n,
        );
        for checker in [
            Grid { side }.checker().spawn_bfs().join(),
            Grid { side }.checker().spawn_dfs().join(),
            Grid { side }.checker().threads(4).spawn_dfs().join(),
        ] {
            assert_eq!(counts(&checker), expected, "side {side}");
        }
    }
}

#[test]
fn a_join_of_two_paths_is_one_state_and_two_steps() {
    // 0 -> 1 -> 3 and 0 -> 2 -> 3: four states, four steps.
    let checker = DGraph::with_properties(Vec::new())
        .with_path(vec![0, 1, 3])
        .with_path(vec![0, 2, 3])
        .check();
    assert_eq!(counts(&checker), (4, 4, 4, 2));
}

#[test]
pub fn the_state_bound_ends_a_run_naming_it() {
    for checker in [
        Unbounded.checker().max_states(100).spawn_bfs().join(),
        Unbounded.checker().max_states(100).spawn_dfs().join(),
        Unbounded
            .checker()
            .max_states(100)
            .threads(4)
            .spawn_bfs()
            .join(),
    ] {
        match checker.outcome() {
            Err(SweepError::Bounded {
                bound: Bound::States(100),
                receipt,
            }) => assert_eq!(receipt.states(), 100),
            other => panic!("expected the state bound, got {other:?}"),
        }
        assert!(matches!(
            checker.assert_properties(),
            Err(SweepError::Bounded { .. })
        ));
    }
}

#[test]
fn the_state_bound_at_the_size_of_the_space_is_not_reached() {
    let checker = Grid { side: 2 }.checker().max_states(9).spawn_bfs().join();
    assert_eq!(checker.outcome().unwrap().states(), 9);
    let bounded = Grid { side: 2 }.checker().max_states(8).spawn_bfs().join();
    assert!(matches!(
        bounded.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::States(8),
            ..
        })
    ));
}

#[test]
fn the_depth_bound_ends_a_run_naming_it() {
    // Depth 3 leaves (2, 2) unvisited: the 8 points with x + y <= 3 are.
    for checker in [
        Grid { side: 2 }.checker().max_depth(3).spawn_bfs().join(),
        Grid { side: 2 }.checker().max_depth(3).spawn_dfs().join(),
    ] {
        match checker.outcome() {
            Err(SweepError::Bounded {
                bound: Bound::Depth(3),
                receipt,
            }) => {
                assert_eq!(receipt.states(), 8);
                assert_eq!(receipt.depth(), 3);
            }
            other => panic!("expected the depth bound, got {other:?}"),
        }
    }
}

#[test]
fn the_depth_bound_at_the_depth_of_the_space_is_not_reached() {
    // (2, 2), at depth 4, has no next state on the grid: nothing is cut.
    let checker = Grid { side: 2 }.checker().max_depth(4).spawn_bfs().join();
    assert_eq!(counts(&checker), (9, 24, 12, 4));
}

#[test]
fn the_depth_bound_ignores_next_states_already_generated() {
    // 0 -> 1 -> 0: at depth 1, the only next state of 1 is 0, generated.
    let checker = DGraph::with_properties(Vec::new())
        .with_path(vec![0, 1, 0])
        .checker()
        .max_depth(1)
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 2);
}

#[test]
fn the_depth_bound_is_not_named_for_a_next_state_visited_later() {
    // 0 -> 2 -> 3 -> 4 and 0 -> 1 -> 4, depth 2: depth first expands 2
    // first, and 4, cut below 3, is visited later below 1.
    let model = || {
        DGraph::with_properties(Vec::new())
            .with_path(vec![0, 2, 3, 4])
            .with_path(vec![0, 1, 4])
    };
    for threads in [1, 2, 4] {
        for checker in [
            model()
                .checker()
                .max_depth(2)
                .threads(threads)
                .spawn_bfs()
                .join(),
            model()
                .checker()
                .max_depth(2)
                .threads(threads)
                .spawn_dfs()
                .join(),
        ] {
            assert_eq!(checker.outcome().unwrap().states(), 5, "{threads} threads");
        }
    }
}

#[test]
fn the_depth_bound_is_named_for_one_next_state_of_several_never_visited() {
    // As above, with 3 -> 5: depth first cuts 4 and 5 below 3; 4 is
    // visited later below 1, 5 never is.
    let model = || {
        DGraph::with_properties(Vec::new())
            .with_path(vec![0, 2, 3, 4])
            .with_path(vec![0, 2, 3, 5])
            .with_path(vec![0, 1, 4])
    };
    for threads in [1, 4] {
        for checker in [
            model()
                .checker()
                .max_depth(2)
                .threads(threads)
                .spawn_bfs()
                .join(),
            model()
                .checker()
                .max_depth(2)
                .threads(threads)
                .spawn_dfs()
                .join(),
        ] {
            match checker.outcome() {
                Err(SweepError::Bounded {
                    bound: Bound::Depth(2),
                    receipt,
                }) => assert_eq!(receipt.states(), 5),
                other => panic!("expected the depth bound, got {other:?}"),
            }
        }
    }
}

#[test]
fn a_timeout_already_passed_starts_no_block() {
    for checker in [
        Grid { side: 2 }
            .checker()
            .timeout(Duration::ZERO)
            .spawn_bfs()
            .join(),
        Grid { side: 2 }
            .checker()
            .timeout(Duration::ZERO)
            .spawn_dfs()
            .join(),
        Grid { side: 2 }
            .checker()
            .timeout(Duration::ZERO)
            .threads(4)
            .spawn_bfs()
            .join(),
    ] {
        match checker.outcome() {
            Err(SweepError::Bounded {
                bound: Bound::Time(Duration::ZERO),
                receipt,
            }) => assert_eq!(receipt.states(), 0),
            other => panic!("expected the time bound, got {other:?}"),
        }
    }
}

/// A state 0 that leads to 1, and a state 1 whose actions take `delay`
/// to compute and lead nowhere.
struct Slow {
    delay: Duration,
}

impl Model for Slow {
    type State = u8;
    type Action = u8;

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<u8>) {
        match *state {
            0 => actions.push(1),
            _ => std::thread::sleep(self.delay),
        }
    }

    fn next_state(&self, _: &u8, action: u8) -> Option<u8> {
        Some(action)
    }
}

#[test]
fn a_run_that_empties_its_frontier_after_the_timeout_is_complete() {
    // The last state's visit starts before the timeout and ends after it;
    // the frontier is then empty, every state visited.
    let checker = Slow {
        delay: Duration::from_millis(1_000),
    }
    .checker()
    .timeout(Duration::from_millis(500))
    .spawn_bfs()
    .join();
    let receipt = checker.outcome().unwrap();
    assert_eq!(receipt.states(), 2);
    assert!(receipt.elapsed() >= Duration::from_millis(1_000));
}

#[test]
fn the_time_bound_ends_a_run_naming_it() {
    let timeout = Duration::from_millis(100);
    for checker in [
        Unbounded.checker().timeout(timeout).spawn_bfs().join(),
        Unbounded.checker().timeout(timeout).spawn_dfs().join(),
        Unbounded
            .checker()
            .timeout(timeout)
            .threads(4)
            .spawn_bfs()
            .join(),
    ] {
        assert!(checker.is_done());
        match checker.outcome() {
            Err(SweepError::Bounded {
                bound: Bound::Time(time),
                receipt,
            }) => {
                assert_eq!(time, timeout);
                assert!(receipt.states() > 0);
                assert!(receipt.elapsed() >= timeout);
            }
            other => panic!("expected the time bound, got {other:?}"),
        }
    }
}

#[test]
fn a_space_exhausted_before_the_timeout_is_complete() {
    let checker = LinearEquation { a: 2, b: 4, c: 7 }
        .checker()
        .timeout(Duration::from_secs(60))
        .spawn_bfs()
        .join();
    let receipt: Receipt = checker.outcome().unwrap();
    assert_eq!(receipt.states(), 256 * 256);
    assert!(receipt.elapsed() < Duration::from_secs(60));
}

#[test]
fn a_state_bound_reached_first_is_the_one_named() {
    let checker = Unbounded
        .checker()
        .max_states(10)
        .max_depth(1_000)
        .timeout(Duration::from_secs(60))
        .spawn_bfs()
        .join();
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::States(10),
            ..
        })
    ));
}
