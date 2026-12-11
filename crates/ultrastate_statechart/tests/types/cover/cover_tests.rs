// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Cover`. They hold in an exploration's build too, where
//! nothing is counted:
//!
//!   RUSTFLAGS="--cfg ultrastate_explore" cargo test -p ultrastate_statechart \
//!       --test ultrastate_statechart_tests --target-dir target/explore -- types::cover

use std::collections::HashSet;
use std::thread::ScopedJoinHandle;
use ultrastate_statechart::{Counts, Cover, Tran, COVER_ON, COVER_SHARDS};

/// A machine of two states that leaves a signal unhandled in each, its
/// counters used by one test only.
mod two {
    use ultrastate_statechart::{signals, statechart, Event};

    signals! {
        /// The signals.
        pub enum Sig { X, Y, Z }
    }

    /// An event that is its signal.
    #[derive(Clone, Copy, Debug)]
    pub struct Ev(pub Sig);

    impl Event for Ev {
        type Signal = Sig;
        fn signal(&self) -> Sig {
            self.0
        }
    }

    /// A context with nothing to do.
    #[derive(Debug, Default)]
    pub struct Cx;

    statechart! {
        machine Two, context Cx, event Ev, signal Sig;
        initial -> a;
        state a { X -> b; }
        state b { Y -> a; }
    }
}

/// The toaster's states without its actions, its counters used by one
/// test only: a shallow history, and every signal unhandled somewhere.
mod oven {
    use ultrastate_statechart::{signals, statechart, Event};

    signals! {
        /// The signals.
        pub enum Sig { OPEN, CLOSE, TOAST, BAKE, OFF }
    }

    /// An event that is its signal.
    #[derive(Clone, Copy, Debug)]
    pub struct Ev(pub Sig);

    impl Event for Ev {
        type Signal = Sig;
        fn signal(&self) -> Sig {
            self.0
        }
    }

    /// A context with nothing to do.
    #[derive(Debug, Default)]
    pub struct Cx;

    statechart! {
        machine Oven, context Cx, event Ev, signal Sig;
        initial -> closed;
        state closed {
            initial -> off;
            history shallow -> off;
            OPEN -> open;
            TOAST -> toasting;
            BAKE -> baking;
            OFF -> off;
        }
        state heating : closed { initial -> toasting; }
        state toasting : heating { OFF -> off; }
        state baking : heating { OFF -> off; }
        state off : closed { OFF; }
        state open { CLOSE -> closed history; }
    }
}

#[test]
fn counting_is_on_in_a_test_build_and_off_in_an_exploration() {
    assert_eq!(COVER_ON, !cfg!(ultrastate_explore));
    assert_eq!(COVER_SHARDS, if COVER_ON { 16 } else { 0 });
}

#[test]
fn a_signal_past_the_last_is_no_other_leafs() {
    // Two leaves of two signals each.
    let cover = Cover::<2, 4>::new(|_| "SIG");
    // Leaf 0, signal 2 of 2: past the last, it would be leaf 1's signal 0.
    cover.miss(0, 2, 2);
    assert_eq!(cover.missed(1, 0, 2), 0);
    assert_eq!(cover.missed(0, 2, 2), 0);
    // A place past what `usize` holds is no place, and no overflow.
    cover.miss(2, 1, usize::MAX);
    assert_eq!(cover.missed(2, 1, usize::MAX), 0);
    cover.miss(1, 1, 2);
    assert_eq!(cover.missed(1, 1, 2), u64::from(COVER_ON));
}

/// `two` started, and dispatched 999 events: X, Y and Z in turn.
fn run_two() {
    use two::{Ev, Sig, Two};
    let mut cx = two::Cx;
    let mut m = Two::start(&mut cx);
    for i in 0..999 {
        let _: Option<Tran> = m.dispatch(&mut cx, &Ev([Sig::X, Sig::Y, Sig::Z][i % 3]));
    }
}

/// What `threads` threads running `two` at once count, read once all are
/// done, and what one thread alone counts.
fn counted_by(threads: usize) -> (Counts, Counts) {
    two::COVER.reset();
    run_two();
    let one = two::COVER.read(&two::GRAPH);
    two::COVER.reset();
    std::thread::scope(|s| {
        for _ in 0..threads {
            let _: ScopedJoinHandle<'_, ()> = s.spawn(run_two);
        }
    });
    (two::COVER.read(&two::GRAPH), one)
}

#[test]
fn a_thread_counts_in_a_shard_while_counting_is_on() {
    assert_eq!(
        ultrastate_statechart::cover_shard().is_some_and(|s| (0..COVER_SHARDS).contains(&s)),
        COVER_ON
    );
}

#[test]
fn threads_counting_one_machine_type_count_the_sum_of_their_counts() {
    // Eight threads, and more threads than shards, some sharing one.
    for threads in [8, COVER_SHARDS + 8] {
        let (all, one) = counted_by(threads);
        let mut sum = Counts::default();
        for _ in 0..threads {
            sum.add(&one);
        }
        assert_eq!(all, sum, "{threads} threads");
        // Each run takes the machine's initial transition and enters `a`,
        // then 333 times takes X into `b`, Y back into `a`, and leaves Z
        // unhandled in `a`: a transition and an entry each for X and Y.
        // Nothing is counted where counting is off.
        let total: u64 = one.rows().iter().sum();
        assert_eq!(total, if COVER_ON { 2 + 333 * 4 } else { 0 });
        let missed: Vec<u64> = one.unhandled().iter().map(|u| u.count()).collect();
        assert_eq!(missed, if COVER_ON { vec![333] } else { vec![] });
    }
}

/// The configurations of `oven` reached from its start: `off`,
/// `toasting` and `baking`, and `open` with `closed`'s history holding
/// `off` or `heating`.
const STATES: usize = 5;

/// Every configuration of `oven` reached from its start, each offered
/// every signal: the configurations visited, and the steps taken.
fn explore_oven() -> (usize, usize) {
    use oven::{Ev, Oven, Sig};
    let mut cx = oven::Cx;
    let start = Oven::start(&mut cx);
    let mut seen = HashSet::from([start]);
    let mut frontier = vec![start];
    let mut steps = 0;
    while let Some(m) = frontier.pop() {
        for sig in [Sig::OPEN, Sig::CLOSE, Sig::TOAST, Sig::BAKE, Sig::OFF] {
            let mut next = m;
            let _: Option<Tran> = next.dispatch(&mut cx, &Ev(sig));
            steps += 1;
            if seen.insert(next) {
                frontier.push(next);
            }
        }
    }
    (seen.len(), steps)
}

#[test]
fn an_exploration_visits_the_same_states_and_counts_only_where_counting_is_on() {
    oven::COVER.reset();
    let (states, steps) = explore_oven();
    assert_eq!((states, steps), (STATES, STATES * 5));
    let counted: u64 = oven::COVER.read(&oven::GRAPH).rows().iter().sum();
    if COVER_ON {
        assert!(counted > 0);
    } else {
        assert_eq!(counted, 0);
    }
}
