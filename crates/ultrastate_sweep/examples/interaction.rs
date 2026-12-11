// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Actors that model user interaction or other external input, for a system
//! whose actors do not evolve on their own: a client asks a counter to
//! increment, then asks for its count, and succeeds once the count reaches
//! its threshold.
//!
//! The network duplicates messages, so the count grows without end: a
//! check ends at its depth bound, and says so.

use choice::{choice, Choice};
use std::borrow::Cow;
use std::sync::Arc;
use ultrastate_sweep::{
    model_timeout, Actor, ActorModel, Expectation, Id, Model, Out, WriteReporter,
};

/// The threads to check on: as many as the machine runs at once.
fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// The model: a client and a counter, without properties.
pub(crate) fn model() -> ActorModel<choice![Client, Counter], (), u8> {
    model_with(false)
}

/// The model, its counter losing every increment when `loses_increments`:
/// a deliberate bug, which the tests switch on for the checker to find.
pub(crate) fn model_with(loses_increments: bool) -> ActorModel<choice![Client, Counter], (), u8> {
    ActorModel::<choice![Client, Counter], (), u8>::new((), 0)
        .actor(Choice::new(Client {
            threshold: 3,
            counter_addr: 1.into(),
        }))
        .actor(
            Choice::new(Counter {
                initial_state: CounterState {
                    addr: 1.into(),
                    counter: 0,
                },
                loses_increments,
            })
            .or(),
        )
}

/// The model with its property: the client eventually succeeds.
pub(crate) fn checked_model() -> ActorModel<choice![Client, Counter], (), u8> {
    checked(model())
}

/// `model` with its property: the client eventually succeeds.
pub(crate) fn checked(
    model: ActorModel<choice![Client, Counter], (), u8>,
) -> ActorModel<choice![Client, Counter], (), u8> {
    model.property(Expectation::Eventually, "success", |_, state| {
        state.actor_states().iter().any(state_filter_success)
    })
}

/// Runs the subcommand of `args`: `check [DEPTH]`.
pub(crate) fn run(args: &[String]) {
    let depth = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(30);
    match args.first().map(String::as_str) {
        Some("check") => {
            println!("Model checking the interaction to depth {depth}.");
            let _checker = checked_model()
                .checker()
                .threads(thread_count())
                .max_depth(depth)
                .spawn_bfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./interaction check [DEPTH]");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}

/// Whether `s` is the state of a client that succeeded; shows the `choice!`
/// macro destructuring a state.
pub(crate) fn state_filter_success(s: &Arc<choice![InputState, CounterState]>) -> bool {
    match s.as_ref() {
        choice!(0 -> v) => v.success, // Client
        choice!(1 -> _v) => false,    // CounterState
        choice!(2 -> !) => false,     // Never
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub(crate) enum Msg {
    IncrementRequest(CounterSize),
    ReportRequest(),
    ReplyCount(CounterSize),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Counter {
    pub(crate) initial_state: CounterState,
    /// The deliberate bug of [`model_with`]: an increment changes nothing.
    pub(crate) loses_increments: bool,
}

pub(crate) type CounterSize = u32;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct CounterState {
    pub(crate) addr: Id,
    pub(crate) counter: CounterSize,
}

impl Actor for Counter {
    type Msg = Msg;
    type State = CounterState;
    type Timer = InputTimer;
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        _o: &mut Out<Self>,
    ) -> Self::State {
        self.initial_state
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        src: Id,
        msg: Self::Msg,
        o: &mut Out<Self>,
    ) {
        match msg {
            Msg::IncrementRequest(n) if !self.loses_increments => {
                *state.to_mut() = CounterState {
                    counter: state.counter + n,
                    ..**state
                };
            }
            Msg::ReportRequest() => o.send(src, Msg::ReplyCount(state.counter)),
            Msg::IncrementRequest(_) | Msg::ReplyCount(_) => {}
        }
    }
}

pub(crate) struct Client {
    /// The count the client waits for.
    pub(crate) threshold: CounterSize,
    pub(crate) counter_addr: Id,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct InputState {
    pub(crate) wait_cycles: u32,
    pub(crate) success: bool,
}

/// Timers fire at any step in a model: to order the client's actions, each
/// timer is set by the event that precedes it.
#[derive(Clone, Debug, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub(crate) enum InputTimer {
    ClientInput,
    ClientQuery,
}

impl Actor for Client {
    type Msg = Msg;
    type State = InputState;
    type Timer = InputTimer;
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        o: &mut Out<Self>,
    ) -> Self::State {
        o.set_timer(InputTimer::ClientInput, model_timeout());
        InputState {
            wait_cycles: 0,
            success: false,
        }
    }

    fn on_msg(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        _src: Id,
        msg: Self::Msg,
        _o: &mut Out<Self>,
    ) {
        if let Msg::ReplyCount(n) = msg {
            if n >= self.threshold {
                state.to_mut().success = true;
            }
        }
    }

    fn on_timeout(
        &self,
        _id: Id,
        state: &mut Cow<'_, Self::State>,
        timer: &Self::Timer,
        o: &mut Out<Self>,
    ) {
        match timer {
            InputTimer::ClientInput => {
                // The query is set to follow the increment.
                o.set_timer(InputTimer::ClientQuery, model_timeout());
                o.send(self.counter_addr, Msg::IncrementRequest(3));
                state.to_mut().wait_cycles += 1;
            }
            InputTimer::ClientQuery => {
                o.send(self.counter_addr, Msg::ReportRequest());
                state.to_mut().wait_cycles += 1;
            }
        }
    }
}
