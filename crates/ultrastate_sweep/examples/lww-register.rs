// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A last-writer-wins register, a state-based CRDT, replicated on actors
//! whose clocks drift: each actor chooses at random to write a value or to
//! move its clock, and broadcasts its register after a write.
//!
//! The choices never end, so a check ends at its depth bound, and says so.

use std::borrow::Cow;
use ultrastate_sweep::{
    Actor, ActorModel, ActorModelState, CheckerBuilder, Expectation, Id, Model, Network, Out,
    WriteReporter,
};

/// A Last Write Wins (LWW) register, implemented as a state-based CRDT.
/// <https://www.bartoszsypytkowski.com/the-state-of-a-state-based-crdts/#lastwritewinsregister>.
#[derive(Hash, PartialEq, Eq, PartialOrd, Ord, Debug, Clone)]
pub(crate) struct LwwRegister<T> {
    value: T,
    timestamp: u128,
    updater_id: usize,
}

impl<T: Clone> LwwRegister<T> {
    fn merge(a: &Self, b: &Self) -> Self {
        if (a.timestamp, a.updater_id) > (b.timestamp, b.updater_id) {
            a.clone()
        } else {
            b.clone()
        }
    }

    /// The merge without the tie-break: of two writes at the same time, the
    /// one that arrives last wins. The deliberate bug of
    /// [`model_with`].
    fn merge_by_arrival(a: &Self, b: &Self) -> Self {
        if a.timestamp > b.timestamp {
            a.clone()
        } else {
            b.clone()
        }
    }

    fn set(&mut self, value: T, timestamp: u128, updater_id: usize) {
        self.value = value;
        self.timestamp = timestamp;
        self.updater_id = updater_id;
    }
}

#[derive(Hash, Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub(crate) enum Value {
    A,
    B,
    C,
}

#[derive(Ord, PartialOrd, Eq, PartialEq, Clone, Debug, Hash)]
pub(crate) enum LwwActorActions<T> {
    SetValue(T),
    SetTime(u128),
}

#[derive(Hash, Debug, PartialEq, Eq, Clone)]
pub(crate) struct LwwActorState {
    register: Option<LwwRegister<Value>>,
    local_clock: u128,
    maximum_used_clock: u128,
}

impl LwwActorState {
    fn new() -> Self {
        Self {
            register: None,
            local_clock: 1000,
            maximum_used_clock: 1000,
        }
    }
}

#[derive(Clone)]
pub(crate) struct LwwActor {
    peers: Vec<Id>,
    /// The deliberate bug of [`model_with`].
    ties_by_arrival: bool,
}

impl LwwActor {
    fn populate_choices(o: &mut Out<Self>, time: u128) {
        o.choose_random(
            "node_action",
            vec![
                LwwActorActions::SetValue(Value::A),
                LwwActorActions::SetValue(Value::B),
                LwwActorActions::SetValue(Value::C),
                LwwActorActions::SetTime(time.saturating_add(1)),
                LwwActorActions::SetTime(time.saturating_sub(1)),
            ],
        );
    }
}

impl Actor for LwwActor {
    type Msg = LwwRegister<Value>;
    type Timer = ();
    type State = LwwActorState;
    type Random = LwwActorActions<Value>;
    type Storage = ();

    fn on_start(&self, _: Id, _: &Option<Self::Storage>, o: &mut Out<Self>) -> Self::State {
        let state = LwwActorState::new();
        Self::populate_choices(o, state.local_clock);
        state
    }

    fn on_random(
        &self,
        id: Id,
        state: &mut Cow<'_, Self::State>,
        random: &Self::Random,
        o: &mut Out<Self>,
    ) {
        match random {
            LwwActorActions::SetValue(value) => {
                let state_mut = state.to_mut();
                let register = match state_mut.register.take() {
                    Some(mut register) => {
                        // A clock value unique to this node.
                        let clock = state_mut.local_clock.max(state_mut.maximum_used_clock + 1);
                        register.set(value.clone(), clock, usize::from(id));
                        state_mut.maximum_used_clock = clock;
                        register
                    }
                    None => LwwRegister {
                        value: value.clone(),
                        timestamp: state_mut.local_clock,
                        updater_id: usize::from(id),
                    },
                };
                o.broadcast(self.peers.iter(), &register);
                state_mut.register = Some(register);
            }
            LwwActorActions::SetTime(time) => {
                state.to_mut().local_clock = *time;
            }
        }
        Self::populate_choices(o, state.local_clock);
    }

    fn on_msg(
        &self,
        _: Id,
        state: &mut Cow<'_, Self::State>,
        _: Id,
        msg: Self::Msg,
        _: &mut Out<Self>,
    ) {
        let state_mut = state.to_mut();
        let merged = match &state_mut.register {
            Some(register) if self.ties_by_arrival => LwwRegister::merge_by_arrival(register, &msg),
            Some(register) => LwwRegister::merge(register, &msg),
            None => msg,
        };
        state_mut.register = Some(merged);
    }
}

/// The checker of `num_actors` replicas, each a peer of all.
pub(crate) fn build_checker(num_actors: usize) -> CheckerBuilder<ActorModel<LwwActor>> {
    model_with(num_actors, false).checker()
}

/// The model of `num_actors` replicas, which break a tie between two writes
/// at the same time by arrival when `ties_by_arrival`: a deliberate bug,
/// which the tests switch on for the checker to find.
pub(crate) fn model_with(num_actors: usize, ties_by_arrival: bool) -> ActorModel<LwwActor> {
    let nodes: Vec<_> = (0..num_actors).map(Id::from).collect();
    ActorModel::new((), ())
        .actors((0..num_actors).map(|_| LwwActor {
            peers: nodes.clone(),
            ties_by_arrival,
        }))
        .init_network(Network::new_unordered_nonduplicating([]))
        .property(Expectation::Always, "eventually consistent", |_, state| {
            // With no message in flight, the replicas agree. Unlike an
            // `eventually` property, a transient agreement does not count.
            !state.network().is_empty()
                || state
                    .actor_states()
                    .windows(2)
                    .all(|pair| pair[0].register == pair[1].register)
        })
}

/// Whether every replica's clock stands where it started: no clock set, and
/// no replica that wrote after it held a value. A boundary under which each
/// replica writes at most once, all at the same time.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the tests bound the deliberate bug with it")
)]
pub(crate) fn clocks_unmoved(state: &ActorModelState<LwwActor>) -> bool {
    let start = LwwActorState::new();
    state.actor_states().iter().all(|replica| {
        (replica.local_clock, replica.maximum_used_clock)
            == (start.local_clock, start.maximum_used_clock)
    })
}

/// Runs the subcommand of `args`: `check [CLIENT_COUNT] [DEPTH]`.
pub(crate) fn run(args: &[String]) {
    let client_count = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(2);
    let depth = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(8);
    match args.first().map(String::as_str) {
        Some("check") => {
            println!(
                "Model checking a last-writer-wins register with {client_count} clients to depth {depth}."
            );
            let _checker = build_checker(client_count)
                .max_depth(depth)
                .spawn_dfs()
                .report(&mut WriteReporter::new(&mut std::io::stdout()));
        }
        _ => {
            println!("USAGE:");
            println!("  ./lww-register check [CLIENT_COUNT] [DEPTH]");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args);
}
