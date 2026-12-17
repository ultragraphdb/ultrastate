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
use ultrastate_sweep::{
    Bound, Id, Model, Path, PathRecorder, Property, Representative, Rewrite, RewritePlan,
    StateRecorder, SweepError,
};

#[test]
fn visits_states_in_bfs_order() {
    let (recorder, accessor) = StateRecorder::new_with_accessor();
    let checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .visitor(recorder)
        .max_states(8)
        .spawn_bfs()
        .join();
    assert_eq!(
        accessor(),
        vec![
            (0, 0),
            (1, 0),
            (0, 1),
            (2, 0),
            (1, 1),
            (0, 2),
            (3, 0),
            (2, 1)
        ]
    );
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::States(8),
            ..
        })
    ));
}

#[test]
fn visits_states_in_dfs_order() {
    let (recorder, accessor) = StateRecorder::new_with_accessor();
    let _checker = LinearEquation { a: 2, b: 10, c: 14 }
        .checker()
        .visitor(recorder)
        .max_states(28)
        .spawn_dfs()
        .join();
    let expected: Vec<(u8, u8)> = (0..28).map(|y| (0, y)).collect();
    assert_eq!(accessor(), expected);
}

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

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Sys;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct SysState(Vec<ProcState>);

/// A process goes from `Loading` to `Running`, then between `Running` and
/// `Paused`. Sorting by this order puts `Paused` first, so a representative
/// may reorder processes; a path must continue from the state reached, not
/// from its representative, or it would take steps no process can take.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum ProcState {
    Paused,
    Loading,
    Running,
}

impl Model for Sys {
    type Action = Id;
    type State = SysState;

    fn init_states(&self) -> Vec<SysState> {
        vec![SysState(vec![ProcState::Loading, ProcState::Loading])]
    }

    fn actions(&self, _: &Self::State, actions: &mut Vec<Self::Action>) {
        actions.push(Id::from(0_usize));
        actions.push(Id::from(1_usize));
    }

    fn next_state(&self, state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let i = usize::from(action);
        let mut state = state.clone();
        state.0[i] = match state.0[i] {
            ProcState::Loading | ProcState::Paused => ProcState::Running,
            ProcState::Running => ProcState::Paused,
        };
        Some(state)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("visit all states", |_, _| true),
            Property::sometimes("a process pauses", |_, s: &SysState| {
                s.0[0] == ProcState::Paused || s.0[1] == ProcState::Paused
            }),
        ]
    }
}

impl Representative for SysState {
    fn representative(&self) -> Self {
        let plan = RewritePlan::from_values_to_sort(&self.0);
        SysState(plan.reindex(&self.0))
    }
}

impl Rewrite<Id> for ProcState {
    fn rewrite<S>(&self, _: &RewritePlan<Id, S>) -> Self {
        self.clone()
    }
}

#[test]
fn can_apply_symmetry_reduction() {
    assert_eq!(
        Sys.checker().spawn_dfs().join().outcome().unwrap().states(),
        9
    );
    assert_eq!(
        Sys.checker().spawn_bfs().join().outcome().unwrap().states(),
        9
    );

    // `PathRecorder` replays each path; an invalid one fails the run.
    for checker in [
        Sys.checker()
            .symmetry()
            .visitor(PathRecorder::new_with_accessor().0)
            .spawn_dfs()
            .join(),
        Sys.checker()
            .symmetry()
            .visitor(PathRecorder::new_with_accessor().0)
            .spawn_bfs()
            .join(),
    ] {
        assert_eq!(checker.assert_properties().unwrap().states(), 6);
    }
}

#[test]
fn symmetry_fn_takes_any_representative() {
    // Every state is its own class but for the order of the processes.
    let checker = Sys
        .checker()
        .symmetry_fn(|state| {
            let mut sorted = state.0.clone();
            sorted.sort();
            SysState(sorted)
        })
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 6);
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
    // Every thread but the first panics at its first visit, which it makes
    // only once the first shares its frontier. The threads left must stop,
    // or the first would wait for ever on the thread that panicked.
    let checker = LinearEquation { a: 2, b: 4, c: 7 }
        .checker()
        .threads(4)
        .visitor(|_: Path<(u8, u8), Guess>| {
            assert_eq!(
                std::thread::current().name(),
                Some("sweep-0"),
                "a visit on another thread"
            );
        })
        .spawn_bfs()
        .join();
    match checker.outcome() {
        Err(SweepError::Panicked { message }) => {
            assert!(message.contains("a visit on another thread"), "{message}");
        }
        other => panic!("expected a panic, got {other:?}"),
    }
}
