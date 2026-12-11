// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An actor model as a model.

use crate::{
    Actor, ActorModel, ActorModelAction, ActorModelState, Id, Model, Out, Property, RandomChoices,
    Timers,
};
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;

impl<A, C, H> Model for ActorModel<A, C, H>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    type State = ActorModelState<A, H>;
    type Action = ActorModelAction<A::Msg, A::Timer, A::Random>;

    /// The one initial state: each actor started in order, its commands
    /// applied before the next starts.
    fn init_states(&self) -> Vec<Self::State> {
        let count = self.actors.len();
        let mut state = ActorModelState::new(
            Vec::with_capacity(count),
            self.init_network.clone(),
            vec![Timers::new(); count],
            vec![RandomChoices::default(); count],
            vec![false; count],
            self.init_history.clone(),
            vec![None; count],
        );
        for (index, actor) in self.actors.iter().enumerate() {
            let id = Id::from(index);
            let mut out = Out::new();
            let actor_state = actor.on_start(id, &state.actor_storages[index], &mut out);
            state.actor_states.push(Arc::new(actor_state));
            self.process_commands(id, out, &mut state);
        }
        vec![state]
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        self.offered_actions(state, actions);
    }

    /// The state `action` leads to from `last`; `None` for a no-op, and for
    /// an action `last` does not offer that delivers or drops a message
    /// not in flight, recovers a live actor, or names an actor the model
    /// lacks.
    fn next_state(&self, last: &Self::State, action: Self::Action) -> Option<Self::State> {
        match action {
            ActorModelAction::Drop(envelope) => Self::drop_msg(last, envelope),
            ActorModelAction::Deliver { src, dst, msg } => self.deliver(last, src, dst, msg),
            ActorModelAction::Timeout(id, timer) => self.timeout(last, id, &timer),
            ActorModelAction::Crash(id) => Self::crash(last, id),
            ActorModelAction::Recover(id) => self.recover(last, id),
            ActorModelAction::SelectRandom { actor, key, random } => {
                self.select_random(last, actor, &key, &random)
            }
        }
    }

    fn properties(&self) -> Vec<Property<Self>> {
        self.properties.clone()
    }

    fn within_boundary(&self, state: &Self::State) -> bool {
        (self.within_boundary)(&self.cfg, state)
    }
}
