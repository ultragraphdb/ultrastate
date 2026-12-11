// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Threads that increment a shared count under a lock: each takes the
//! lock, reads the count, writes it incremented, and releases the lock, so
//! no increment is lost (`fin`) and at most one thread holds the lock
//! (`mutex`).

use ultrastate_sweep::{Model, Property, Representative, WriteReporter};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// An action of a thread.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Action {
    /// The thread takes the lock.
    Lock(usize),
    /// The thread reads the shared state.
    Read(usize),
    /// The thread writes the shared state.
    Write(usize),
    /// The thread releases the lock.
    Release(usize),
}

#[derive(Debug, Clone, Default, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct ProcState {
    /// Thread_local state.
    t: u8,
    /// Program counter.
    pc: u8,
}

/// The shared state, the lock and each thread's state.
#[derive(Debug, Clone, Default, Hash, PartialEq)]
pub(crate) struct State {
    i: u8,
    lock: bool,
    s: Vec<ProcState>,
    /// A deliberate bug, which the tests switch on for the checker to find:
    /// a thread takes the lock while another holds it.
    ignores_the_lock: bool,
}

impl State {
    /// The initial state of `n` threads.
    pub(crate) fn new(n: usize) -> Self {
        Self {
            i: 0,
            lock: false,
            s: vec![ProcState { t: 0, pc: 0 }; n],
            ignores_the_lock: false,
        }
    }

    /// The same, with the deliberate bug: the lock is taken while held.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the tests switch the deliberate bug on")
    )]
    pub(crate) fn ignoring_the_lock(self) -> Self {
        Self {
            ignores_the_lock: true,
            ..self
        }
    }
}

impl Representative for State {
    fn representative(&self) -> Self {
        let mut main_array = self.s.clone();
        main_array.sort();
        Self {
            i: self.i,
            lock: self.lock,
            s: main_array,
            ignores_the_lock: self.ignores_the_lock,
        }
    }
}

impl Model for State {
    type State = State;
    type Action = Action;

    fn init_states(&self) -> Vec<Self::State> {
        vec![self.clone()]
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        for thread_id in 0..self.s.len() {
            match state.s[thread_id].pc {
                0 if !state.lock || self.ignores_the_lock => {
                    actions.push(Action::Lock(thread_id));
                }
                1 => actions.push(Action::Read(thread_id)),
                2 => actions.push(Action::Write(thread_id)),
                3 if state.lock => actions.push(Action::Release(thread_id)),
                _ => {}
            }
        }
    }

    fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let mut state = last_state.clone();
        match action {
            Action::Lock(n) => {
                state.s[n].pc = 1;
                state.lock = true;
            }
            Action::Read(n) => {
                state.s[n].pc = 2;
                state.s[n].t = last_state.i;
            }
            Action::Write(n) => {
                state.s[n].pc = 3;
                state.i = last_state.s[n].t + 1;
            }
            Action::Release(n) => {
                state.s[n].pc = 4;
                state.lock = false;
            }
        }
        Some(state)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::<Self>::always("fin", |_, state: &State| {
                state.s.iter().filter(|s| s.pc >= 3).count() == usize::from(state.i)
            }),
            Property::<Self>::always("mutex", |_, state: &State| {
                state.s.iter().filter(|s| s.pc >= 1 && s.pc < 4).count() <= 1
            }),
        ]
    }
}

/// Runs the subcommand of `args`: `check [THREAD_COUNT]` or
/// `check-sym [THREAD_COUNT]`.
pub(crate) fn run(args: &[String]) {
    let threads = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(3);
    match args.first().map(String::as_str) {
        Some("check") => {
            println!("Model checking increment_lock with {threads} threads.");
            let _checker = State::new(threads)
                .checker()
                .threads(thread_count())
                .spawn_dfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        Some("check-sym") => {
            println!(
                "Model checking increment_lock with {threads} threads using symmetry reduction."
            );
            let _checker = State::new(threads)
                .checker()
                .threads(thread_count())
                .symmetry()
                .spawn_dfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./increment_lock check [THREAD_COUNT]");
            println!("  ./increment_lock check-sym [THREAD_COUNT]");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
