// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A state of an actor model: every actor's state, the network, the timers
//! and random choices, crashes, storage and history.

mod actor_model_state_traits;

use crate::{Actor, Network, RandomChoices, Timers};
use std::sync::Arc;

/// A state of an [`ActorModel`](crate::ActorModel). Each per-actor vector
/// is indexed by the actor's [`Id`](crate::Id).
pub struct ActorModelState<A: Actor, H = ()> {
    pub(crate) actor_states: Vec<Arc<A::State>>,
    pub(crate) network: Network<A::Msg>,
    pub(crate) timers_set: Vec<Timers<A::Timer>>,
    pub(crate) random_choices: Vec<RandomChoices<A::Random>>,
    pub(crate) crashed: Vec<bool>,
    pub(crate) history: H,
    pub(crate) actor_storages: Vec<Option<A::Storage>>,
}

impl<A: Actor, H> ActorModelState<A, H> {
    /// The state of the given parts.
    pub fn new(
        actor_states: Vec<Arc<A::State>>,
        network: Network<A::Msg>,
        timers_set: Vec<Timers<A::Timer>>,
        random_choices: Vec<RandomChoices<A::Random>>,
        crashed: Vec<bool>,
        history: H,
        actor_storages: Vec<Option<A::Storage>>,
    ) -> Self {
        Self {
            actor_states,
            network,
            timers_set,
            random_choices,
            crashed,
            history,
            actor_storages,
        }
    }

    /// Each actor's state.
    pub fn actor_states(&self) -> &[Arc<A::State>] {
        &self.actor_states
    }

    /// The messages in flight.
    pub fn network(&self) -> &Network<A::Msg> {
        &self.network
    }

    /// Each actor's timers.
    pub fn timers_set(&self) -> &[Timers<A::Timer>] {
        &self.timers_set
    }

    /// Each actor's random choices.
    pub fn random_choices(&self) -> &[RandomChoices<A::Random>] {
        &self.random_choices
    }

    /// Whether each actor is crashed.
    pub fn crashed(&self) -> &[bool] {
        &self.crashed
    }

    /// The history the model records.
    pub fn history(&self) -> &H {
        &self.history
    }

    /// Each actor's storage, if saved.
    pub fn actor_storages(&self) -> &[Option<A::Storage>] {
        &self.actor_storages
    }
}
