// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check of `eventually` properties under fairness: its bounds, its
//! loops under symmetry, many classes, a path that does not replay, and how
//! a panic or a dropped run stops it.

use crate::utils_tests::livelock::{Act, TRYING};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use ultrastate_sweep::{Bound, Fairness, Model, Property, SweepError};

/// Every action.
fn any<M: Model>(_: &M, _: usize, _: &M::Action) -> bool {
    true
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

/// How a chain's property decides.
#[derive(Clone, Copy)]
enum Slow {
    /// At once.
    No,
    /// Through [`slow_never`].
    Timed,
    /// Through [`dropped_never`].
    Dropped,
}

/// A chain of states from 0 to `len`, its step weakly fair; `slow` says
/// how its property decides.
struct Chain {
    len: u32,
    slow: Slow,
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

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("step", 0, any)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        match self.slow {
            Slow::No => vec![Property::eventually("never", |_, _| false)],
            Slow::Timed => vec![Property::eventually("never", |_, _| slow_never())],
            Slow::Dropped => vec![Property::eventually("never", |_, _| dropped_never())],
        }
    }
}

#[test]
fn a_state_cut_at_the_depth_bound_is_not_terminal_and_no_fair_behavior_is_not_claimed() {
    let checker = Chain {
        len: 10,
        slow: Slow::No,
    }
    .checker()
    .max_depth(3)
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("never"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::Depth(3),
            ..
        })
    ));
}

/// A chain of states from 0 to 10 whose step belongs to no class: a class
/// is declared, but it holds no action.
struct UnfairChain;

impl Model for UnfairChain {
    type State = u32;
    type Action = ();

    fn init_states(&self) -> Vec<u32> {
        vec![0]
    }

    fn actions(&self, state: &u32, actions: &mut Vec<()>) {
        if *state < 10 {
            actions.push(());
        }
    }

    fn next_state(&self, state: &u32, (): ()) -> Option<u32> {
        Some(state + 1)
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("none", 0, |_, _, _| false)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn a_state_that_enables_no_class_is_a_stuttering_counterexample_under_any_bound() {
    // Every state enables no class, so the behavior may stutter at the
    // first, whether or not a bound cut the chain.
    for checker in [
        UnfairChain.checker().spawn_bfs().join(),
        UnfairChain.checker().max_depth(3).spawn_bfs().join(),
        UnfairChain.checker().max_states(2).spawn_dfs().join(),
    ] {
        let found = checker.discovery("never").unwrap();
        assert_eq!(found.loop_start(), None);
        assert_eq!(found.into_states(), vec![0]);
    }
}

#[test]
fn a_state_left_unvisited_at_the_state_bound_is_not_terminal() {
    let checker = Chain {
        len: 10,
        slow: Slow::No,
    }
    .checker()
    .max_states(2)
    .spawn_dfs()
    .join();
    assert_eq!(checker.discovery("never"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::States(2),
            ..
        })
    ));
}

#[test]
fn the_terminal_state_of_a_chain_is_a_fair_counterexample() {
    let checker = Chain {
        len: 50,
        slow: Slow::No,
    }
    .checker()
    .spawn_dfs()
    .join();
    let found = checker.discovery("never").unwrap();
    assert_eq!(found.loop_start(), None);
    assert_eq!(found.len(), 50);
    assert_eq!(found.last_state(), &50);
}

#[test]
fn the_check_stops_at_the_time_bound() {
    let checker = Chain {
        len: 5_000,
        slow: Slow::Timed,
    }
    .checker()
    .timeout(Duration::from_millis(50))
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("never"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::Bounded {
            bound: Bound::Time(_),
            ..
        })
    ));
}

#[test]
fn a_dropped_run_stops_its_check() {
    let checker = Chain {
        len: 1_000_000,
        slow: Slow::Dropped,
    }
    .checker()
    .spawn_bfs();
    while DROPPED_CALLS.load(Ordering::Relaxed) == 0 {
        std::thread::yield_now();
    }
    drop(checker);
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

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::strong("step", 0, any)]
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

/// Two values that trade places for ever, the trade weakly fair.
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

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("swap", 0, any)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("equal", |_, s: &(u8, u8)| s.0 == s.1)]
    }
}

#[test]
fn a_fair_loop_returns_to_the_same_state() {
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
fn fairness_under_symmetry_is_refused_and_not_checked() {
    let checker = Swap
        .checker()
        .symmetry_fn(|s| (s.0.min(s.1), s.0.max(s.1)))
        .spawn_bfs()
        .join();
    assert_eq!(checker.discovery("equal"), None);
    assert!(matches!(
        checker.outcome(),
        Err(SweepError::FairnessUnderSymmetry)
    ));
}

/// [`crate::utils_tests::livelock::Livelock`] without waiting, with 70
/// weakly fair classes, of which only the one of index `finish` holds
/// `Finish`, if any.
struct Classes {
    finish: Option<usize>,
}

impl Model for Classes {
    type State = u8;
    type Action = Act;

    fn init_states(&self) -> Vec<u8> {
        vec![TRYING]
    }

    fn actions(&self, state: &u8, actions: &mut Vec<Act>) {
        if *state == TRYING {
            actions.extend([Act::Spin, Act::Finish]);
        }
    }

    fn next_state(&self, _: &u8, action: Act) -> Option<u8> {
        Some(u8::from(action == Act::Finish))
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        (0..70)
            .map(|index| {
                Fairness::weak("class", index, |model: &Self, index, action| {
                    model.finish == Some(index) && *action == Act::Finish
                })
            })
            .collect()
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("finished", |_, s| *s == 1)]
    }
}

#[test]
fn a_class_past_the_first_64_counts() {
    let fair = Classes { finish: Some(69) }.checker().spawn_bfs().join();
    assert_eq!(fair.assert_properties().unwrap().states(), 2);
    // With no class holding `Finish`, trying enables none: the behavior
    // may stutter there.
    let unfair = Classes { finish: None }.checker().spawn_bfs().join();
    assert_eq!(
        unfair.discovery("finished").unwrap().into_states(),
        vec![TRYING]
    );
}

/// A state that loops for ever, whose initial states are none from the
/// third call on.
struct Forgetful {
    calls: AtomicUsize,
}

impl Model for Forgetful {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        if self.calls.fetch_add(1, Ordering::Relaxed) < 2 {
            vec![0]
        } else {
            Vec::new()
        }
    }

    fn actions(&self, _: &u8, actions: &mut Vec<()>) {
        actions.push(());
    }

    fn next_state(&self, _: &u8, (): ()) -> Option<u8> {
        Some(0)
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("loop", 0, any)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn a_counterexample_that_does_not_replay_fails_the_outcome() {
    let checker = Forgetful {
        calls: AtomicUsize::new(0),
    }
    .checker()
    .spawn_bfs()
    .join();
    assert_eq!(checker.discovery("never"), None);
    assert!(matches!(checker.outcome(), Err(SweepError::Replay { .. })));
}

/// An initial state outside the boundary, and fairness.
struct Outside;

impl Model for Outside {
    type State = u8;
    type Action = ();

    fn init_states(&self) -> Vec<u8> {
        vec![9]
    }

    fn actions(&self, _: &u8, _: &mut Vec<()>) {}

    fn next_state(&self, _: &u8, (): ()) -> Option<u8> {
        None
    }

    fn within_boundary(&self, state: &u8) -> bool {
        *state < 5
    }

    fn fairness(&self) -> Vec<Fairness<Self>> {
        vec![Fairness::weak("none", 0, any)]
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![Property::eventually("never", |_, _| false)]
    }
}

#[test]
fn a_run_with_no_state_is_not_reported_as_no_fair_behavior() {
    let checker = Outside.checker().spawn_bfs().join();
    assert_eq!(checker.outcome().unwrap().states(), 0);
}
