// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The order of a run, the paths it keeps, and a panic on one of several threads.

use crate::utils_tests::dials::{Dials, Turn};
use ultrastate_sweep::{Model, Property, SweepError};

#[test]
fn breadth_first_keeps_a_shortest_path_and_visits_every_state() {
    let checker = Dials { goal: Some((2, 1)) }.checker().spawn_bfs().join();
    assert_eq!(checker.assert_properties().unwrap().states(), 256 * 256);
    let found = checker.discovery("at the goal").unwrap().into_actions();
    assert_eq!(found, vec![Turn::Left, Turn::Left, Turn::Right]);
    assert_eq!(
        checker.assert_discovery("at the goal", &[Turn::Right, Turn::Left, Turn::Left]),
        Ok(())
    );
}

#[test]
fn depth_first_keeps_the_path_it_followed_and_visits_every_state() {
    let checker = Dials { goal: Some((2, 1)) }.checker().spawn_dfs().join();
    assert_eq!(checker.assert_properties().unwrap().states(), 256 * 256);
    // The last action offered is followed first: right round the second dial, then on.
    let mut followed = vec![Turn::Right; 255];
    followed.extend([Turn::Left, Turn::Left, Turn::Right, Turn::Right]);
    assert_eq!(
        checker.discovery("at the goal").unwrap().into_actions(),
        followed
    );
    assert_eq!(
        checker.assert_discovery("at the goal", &[Turn::Left, Turn::Left, Turn::Right]),
        Ok(())
    );
}

#[test]
fn several_threads_visit_the_same_states_in_either_order() {
    for checker in [
        Dials { goal: None }.checker().spawn_bfs().join(),
        Dials { goal: None }.checker().spawn_dfs().join(),
        Dials { goal: None }.checker().threads(4).spawn_bfs().join(),
        Dials { goal: None }.checker().threads(4).spawn_dfs().join(),
    ] {
        assert_eq!(checker.assert_no_discovery("at the goal"), Ok(()));
        assert_eq!(checker.outcome().unwrap().states(), 256 * 256);
    }
}

/// A count that a step raises by one or two, below 40.
struct Count;

impl Model for Count {
    type State = u32;
    type Action = u32;

    fn init_states(&self) -> Vec<u32> {
        vec![0]
    }

    fn actions(&self, _: &u32, actions: &mut Vec<u32>) {
        actions.extend([1, 2]);
    }

    fn next_state(&self, count: &u32, by: u32) -> Option<u32> {
        Some(count + by)
    }

    fn within_boundary(&self, count: &u32) -> bool {
        *count < 40
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("under 4", |_, count| *count < 4),
            Property::sometimes("from 5", |_, count| *count >= 5),
        ]
    }
}

#[test]
fn breadth_first_on_several_threads_keeps_a_shortest_path_to_each_discovery() {
    for threads in [1, 4] {
        let checker = Count.checker().threads(threads).spawn_bfs().join();
        assert_eq!(
            checker.discovery("under 4").unwrap().into_actions(),
            vec![2, 2]
        );
        assert_eq!(checker.discovery("from 5").unwrap().len(), 3);
        assert_eq!(checker.outcome().unwrap().depth(), 20);
    }
}

#[test]
fn initial_states_are_visited_in_their_order_breadth_first_and_in_reverse_depth_first() {
    let order = |checker: ultrastate_sweep::Checker<Starts>| {
        checker.discovery("any").unwrap().into_states()
    };
    assert_eq!(order(Starts.checker().spawn_bfs().join()), vec![1]);
    assert_eq!(order(Starts.checker().spawn_dfs().join()), vec![3]);
}

/// Three initial states and no action.
struct Starts;

impl Model for Starts {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![1, 2, 3]
    }

    fn actions(&self, _: &u8, _: &mut Vec<()>) {}

    fn next_state(&self, _: &u8, (): ()) -> Option<u8> {
        None
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::sometimes("any", |_, _| true)]
    }
}

#[test]
pub fn a_panic_on_a_thread_that_shares_the_frontier_ends_the_run() {
    // Each thread but the first panics at its first expansion, which comes only once the first
    // shares its frontier. The others must then stop, or the first would wait for ever.
    let checker = Dials { goal: None }
        .checker()
        .threads(4)
        .observer(|_: &(u8, u8), _: &[Turn]| {
            let name = std::thread::current().name().map(str::to_owned);
            assert_eq!(
                name.as_deref(),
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
