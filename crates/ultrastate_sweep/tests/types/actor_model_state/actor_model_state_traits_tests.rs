// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An actor model state reduced to the representative of its class, and
//! its parts.

use std::sync::Arc;
use ultrastate_sweep::{
    Actor, ActorModelState, Envelope, Id, Network, Out, RandomChoices, Representative, Rewrite,
    RewritePlan, Timers,
};

struct A;

impl Actor for A {
    type Msg = &'static str;
    type State = ActorState;
    type Timer = ();
    type Random = ();
    type Storage = ();

    fn on_start(
        &self,
        _id: Id,
        _storage: &Option<Self::Storage>,
        _o: &mut Out<Self>,
    ) -> Self::State {
        ActorState { acks: Vec::new() }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct ActorState {
    acks: Vec<Id>,
}

impl Rewrite<Id> for ActorState {
    fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
        Self {
            acks: self.acks.rewrite(plan),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct History {
    send_sequence: Vec<Id>,
}

impl Rewrite<Id> for History {
    fn rewrite<S>(&self, plan: &RewritePlan<Id, S>) -> Self {
        Self {
            send_sequence: self.send_sequence.rewrite(plan),
        }
    }
}

fn ids(ids: &[usize]) -> Vec<Id> {
    Id::vec_from(ids.iter().copied())
}

fn acks(ids_acked: &[usize]) -> Arc<ActorState> {
    Arc::new(ActorState {
        acks: ids(ids_acked),
    })
}

fn envelope(src: usize, dst: usize, msg: &'static str) -> Envelope<&'static str> {
    Envelope::new(src.into(), dst.into(), msg)
}

#[test]
fn can_find_representative_from_equivalence_class() {
    let empty_timers = Timers::new();
    let mut non_empty_timers = Timers::new();
    let _set = non_empty_timers.set(());
    let state = ActorModelState::<A, History>::new(
        vec![acks(&[1, 2]), acks(&[]), acks(&[1])],
        Network::new_unordered_duplicating([
            // Id(0) sends peers "Write(X)" and receives two acks.
            envelope(0, 1, "Write(X)"),
            envelope(0, 2, "Write(X)"),
            envelope(1, 0, "Ack(X)"),
            envelope(2, 0, "Ack(X)"),
            // Id(2) sends peers "Write(Y)" and receives one ack.
            envelope(2, 0, "Write(Y)"),
            envelope(2, 1, "Write(Y)"),
            envelope(1, 2, "Ack(Y)"),
        ]),
        vec![
            non_empty_timers.clone(),
            empty_timers.clone(),
            non_empty_timers.clone(),
        ],
        vec![RandomChoices::default(); 3],
        vec![false; 3],
        History {
            // Id(0) and Id(2) send two writes each; Id(2) gets two replies
            // (one delivered), then Id(0) gets two.
            send_sequence: ids(&[0, 0, 2, 2, 1, 0, 1, 2]),
        },
        vec![None; 3],
    );
    // The plan reindexes x[0] <- x[1], x[1] <- x[2], x[2] <- x[0], and
    // renames Id(0) -> Id(2), Id(1) -> Id(0), Id(2) -> Id(1).
    let expected = ActorModelState::<A, History>::new(
        vec![acks(&[]), acks(&[0]), acks(&[0, 1])],
        Network::new_unordered_duplicating([
            envelope(2, 0, "Write(X)"),
            envelope(2, 1, "Write(X)"),
            envelope(0, 2, "Ack(X)"),
            envelope(1, 2, "Ack(X)"),
            envelope(1, 2, "Write(Y)"),
            envelope(1, 0, "Write(Y)"),
            envelope(0, 1, "Ack(Y)"),
        ]),
        vec![empty_timers, non_empty_timers.clone(), non_empty_timers],
        vec![RandomChoices::default(); 3],
        vec![false; 3],
        History {
            send_sequence: ids(&[2, 2, 1, 1, 0, 2, 0, 1]),
        },
        vec![None; 3],
    );
    assert_eq!(state.representative(), expected);
}

#[test]
fn holds_its_parts() {
    let state = ActorModelState::<A, History>::new(
        vec![acks(&[1])],
        Network::new_ordered([envelope(0, 0, "x")]),
        vec![Timers::new()],
        vec![RandomChoices::default()],
        vec![true],
        History {
            send_sequence: ids(&[0]),
        },
        vec![None],
    );
    assert_eq!(state.actor_states(), &[acks(&[1])]);
    assert_eq!(state.network().len(), 1);
    assert_eq!(state.timers_set().len(), 1);
    assert_eq!(state.random_choices().len(), 1);
    assert_eq!(state.crashed(), &[true]);
    assert_eq!(state.history().send_sequence, ids(&[0]));
    assert_eq!(state.actor_storages(), &[None]);
    assert_eq!(state.clone(), state);
    assert!(format!("{state:?}").starts_with("ActorModelState { actor_states: "));
    let started = A.on_start(Id::new(0), &None, &mut Out::new());
    assert!(started.acks.is_empty());
}
