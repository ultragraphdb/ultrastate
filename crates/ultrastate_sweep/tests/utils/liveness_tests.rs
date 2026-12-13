// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check of `eventually` properties after the search: its bounds, its
//! loops under symmetry, and how a panic or a dropped run stops it.

use crate::utils_tests::dgraph::DGraph;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use ultrastate_sweep::{Bound, Model, Property, SweepError};

fn eventually_odd() -> Property<DGraph> {
    Property::eventually("odd", |_, s| s % 2 == 1)
}

#[test]
fn a_state_whose_next_states_were_cut_at_the_depth_bound_is_not_terminal() {
    // 0, 2, 4 at depths 0 to 2; 6, past the bound, closes the cycle 6, 4.
    let checker = DGraph::with_property(eventually_odd())
        .with_path(vec![0, 2, 4, 6, 4])
        .checker()
        .max_depth(2)
        .spawn_bfs()
        .join();
    assert_eq!(checker.discovery("odd"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::Depth(2),
            ..
        })
    ));
}

#[test]
fn a_generated_state_left_unvisited_at_the_state_bound_is_not_terminal() {
    let checker = DGraph::with_property(eventually_odd())
        .with_path(vec![0, 2, 4, 6, 8, 10])
        .checker()
        .max_states(2)
        .spawn_bfs()
        .join();
    assert_eq!(checker.discovery("odd"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::States(2),
            ..
        })
    ));
}

/// Two values that trade places for ever; the order of the two does not
/// matter to the property.
struct Swap;

impl Model for Swap {
    type State = (u8, u8);
    type Action = ();

    fn init_states(&self) -> Vec<(u8, u8)> {
        vec![(0, 1)]
    }

    fn actions(&self, _: &(u8, u8), actions: &mut Vec<()>) {
        actions.push(());
    }

    fn next_state(&self, state: &(u8, u8), (): ()) -> Option<(u8, u8)> {
        Some((state.1, state.0))
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("equal", |_, s: &(u8, u8)| s.0 == s.1)]
    }
}

#[test]
fn a_loop_returns_to_the_same_state() {
    let found = Swap
        .checker()
        .spawn_bfs()
        .join()
        .discovery("equal")
        .unwrap();
    assert_eq!(found.loop_start(), Some(0));
    assert_eq!(found.into_states(), vec![(0, 1), (1, 0), (0, 1)]);
}

#[test]
fn under_symmetry_a_loop_returns_to_an_equivalent_state() {
    let checker = Swap
        .checker()
        .symmetry_fn(|s| (s.0.min(s.1), s.0.max(s.1)))
        .spawn_bfs()
        .join();
    let found = checker.discovery("equal").unwrap();
    assert_eq!(found.loop_start(), Some(0));
    assert_eq!(found.into_states(), vec![(0, 1), (1, 0)]);
    assert_eq!(checker.outcome().unwrap().states(), 1);
}

/// The calls to [`slow_never`] so far.
static SLOW_CALLS: AtomicUsize = AtomicUsize::new(0);

/// The calls to [`dropped_never`] so far: a counter of its own, so that
/// another test's check, running at the same time, cannot move it.
static DROPPED_CALLS: AtomicUsize = AtomicUsize::new(0);

/// False, after 100 µs.
fn slow_never() -> bool {
    let _: usize = SLOW_CALLS.fetch_add(1, Ordering::Relaxed);
    std::thread::sleep(Duration::from_micros(100));
    false
}

/// False, after 100 µs; counted in [`DROPPED_CALLS`].
fn dropped_never() -> bool {
    let _: usize = DROPPED_CALLS.fetch_add(1, Ordering::Relaxed);
    std::thread::sleep(Duration::from_micros(100));
    false
}

/// A chain of states from 0 to `len`; each state but the last has one next
/// state. Its property decides through [`dropped_never`] if `dropped`, else
/// through [`slow_never`].
struct Chain {
    len: u32,
    dropped: bool,
}

impl Model for Chain {
    type State = u32;
    type Action = ();

    fn init_states(&self) -> Vec<u32> {
        vec![0]
    }

    fn actions(&self, state: &u32, actions: &mut Vec<()>) {
        if *state < self.len {
            actions.push(());
        }
    }

    fn next_state(&self, state: &u32, (): ()) -> Option<u32> {
        Some(state + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        if self.dropped {
            vec![Property::eventually("never", |_, _| dropped_never())]
        } else {
            vec![Property::eventually("never", |_, _| slow_never())]
        }
    }
}

#[test]
fn the_check_stops_at_the_time_bound() {
    // The search, which never calls the condition, ends well within the
    // bound; the check, at 100 µs a state, would need 0.5 s for the chain.
    let checker = Chain {
        len: 5_000,
        dropped: false,
    }
    .checker()
    .timeout(Duration::from_millis(50))
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("never"), None);
    assert_eq!(checker.receipt().states(), 5_001);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::Time(_),
            ..
        })
    ));
}

#[test]
fn the_check_finds_the_terminal_state_of_a_chain() {
    let checker = Chain {
        len: 50,
        dropped: false,
    }
    .checker()
    .spawn_dfs()
    .join();
    let found = checker.discovery("never").unwrap();
    assert_eq!(found.loop_start(), None);
    assert_eq!(found.last_state(), &50);
}

#[test]
fn a_dropped_run_stops_its_check() {
    let checker = Chain {
        len: 1_000_000,
        dropped: true,
    }
    .checker()
    .spawn_bfs();
    while DROPPED_CALLS.load(Ordering::Relaxed) == 0 {
        std::thread::yield_now();
    }
    drop(checker);
    // The check looks every 1,024 steps, about 0.1 s here.
    std::thread::sleep(Duration::from_millis(400));
    let after_drop = DROPPED_CALLS.load(Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(DROPPED_CALLS.load(Ordering::Relaxed), after_drop);
}

/// A chain 0, 1, 2 whose last state panics when asked for its actions.
struct PanicsAtTwo;

impl Model for PanicsAtTwo {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![0]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<()>) {
        assert!(*state < 2, "no actions at 2");
        actions.push(());
    }

    fn next_state(&self, state: &u8, (): ()) -> Option<u8> {
        Some(state + 1)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn a_panic_in_the_search_skips_the_check() {
    let checker = PanicsAtTwo.checker().spawn_bfs().join();
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Panicked { .. })
    ));
    assert_eq!(checker.discovery("never"), None);
}

/// Two initial states, 9 outside the boundary, neither with an action.
struct OutsideFirst;

impl Model for OutsideFirst {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![9, 0]
    }

    fn actions(&self, _: &u8, _: &mut Vec<()>) {}

    fn next_state(&self, _: &u8, (): ()) -> Option<u8> {
        None
    }

    fn within_boundary(&self, state: &u8) -> bool {
        *state < 5
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn an_initial_state_outside_the_boundary_is_not_searched() {
    let checker = OutsideFirst.checker().spawn_bfs().join();
    assert_eq!(checker.discovery("never").unwrap().into_states(), vec![0]);
}
