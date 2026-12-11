// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A model of actors exchanging messages over a network.

mod actor_model_actions;
mod actor_model_commands;
mod actor_model_model;
mod actor_model_next_state;

use crate::{Actor, ActorModelState, Envelope, Expectation, LossyNetwork, Network, Property};
use std::fmt::Debug;
use std::hash::Hash;

/// Records a message in the history: the new history, or `None` to keep it.
pub type RecordMsg<C, H, Msg> = fn(cfg: &C, history: &H, envelope: Envelope<&Msg>) -> Option<H>;

/// Whether a state lies within the part of the state space to explore.
pub type ActorBoundary<A, C, H> = fn(cfg: &C, state: &ActorModelState<A, H>) -> bool;

/// A [`Model`](crate::Model) of actors of type `A` exchanging messages over
/// a [`Network`], with a configuration `C` and a history `H` that the model
/// updates as messages are sent and received.
///
/// Its actions are the network's deliveries and losses, timer expiries,
/// crashes and recoveries, and random choices ([`ActorModelAction`](crate::ActorModelAction)).
#[derive(Clone)]
pub struct ActorModel<A, C = (), H = ()>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    actors: Vec<A>,
    cfg: C,
    init_history: H,
    init_network: Network<A::Msg>,
    lossy_network: LossyNetwork,
    max_crashes: usize,
    properties: Vec<Property<ActorModel<A, C, H>>>,
    record_msg_in: RecordMsg<C, H, A::Msg>,
    record_msg_out: RecordMsg<C, H, A::Msg>,
    within_boundary: ActorBoundary<A, C, H>,
}

impl<A, C, H> ActorModel<A, C, H>
where
    A: Actor,
    A::Msg: Ord,
    A::Timer: Ord,
    H: Clone + Debug + Hash,
{
    /// A model with configuration `cfg`, history `init_history`, no actors,
    /// an empty unordered duplicating network that loses no message, no
    /// crashes, no properties, and no boundary.
    pub fn new(cfg: C, init_history: H) -> Self {
        Self {
            actors: Vec::new(),
            cfg,
            init_history,
            init_network: Network::new_unordered_duplicating([]),
            lossy_network: LossyNetwork::No,
            max_crashes: 0,
            properties: Vec::new(),
            record_msg_in: |_, _, _| None,
            record_msg_out: |_, _, _| None,
            within_boundary: |_, _| true,
        }
    }

    /// Adds `actor`, with the next [`Id`](crate::Id).
    #[must_use]
    pub fn actor(mut self, actor: A) -> Self {
        self.actors.push(actor);
        self
    }

    /// Adds `actors`, in order.
    #[must_use]
    pub fn actors(mut self, actors: impl IntoIterator<Item = A>) -> Self {
        self.actors.extend(actors);
        self
    }

    /// Starts with `init_network`, which also sets the network's kind.
    #[must_use]
    pub fn init_network(mut self, init_network: Network<A::Msg>) -> Self {
        self.init_network = init_network;
        self
    }

    /// Whether the network may lose messages.
    #[must_use]
    pub fn lossy_network(mut self, lossy_network: LossyNetwork) -> Self {
        self.lossy_network = lossy_network;
        self
    }

    /// Lets at most `max_crashes` actors be crashed at once.
    #[must_use]
    pub fn max_crashes(mut self, max_crashes: usize) -> Self {
        self.max_crashes = max_crashes;
        self
    }

    /// Adds a property.
    ///
    /// # Panics
    ///
    /// If the model has a property named `name` already.
    #[must_use]
    pub fn property(
        mut self,
        expectation: Expectation,
        name: &'static str,
        condition: fn(&Self, &ActorModelState<A, H>) -> bool,
    ) -> Self {
        assert!(
            !self.properties.iter().any(|p| p.name() == name),
            "Property with name '{name}' already exists"
        );
        self.properties
            .push(Property::new(expectation, name, condition));
        self
    }

    /// Records each message an actor receives in the history.
    #[must_use]
    pub fn record_msg_in(mut self, record_msg_in: RecordMsg<C, H, A::Msg>) -> Self {
        self.record_msg_in = record_msg_in;
        self
    }

    /// Records each message an actor sends in the history.
    #[must_use]
    pub fn record_msg_out(mut self, record_msg_out: RecordMsg<C, H, A::Msg>) -> Self {
        self.record_msg_out = record_msg_out;
        self
    }

    /// Explores only states for which `within_boundary` holds.
    #[must_use]
    pub fn within_boundary(mut self, within_boundary: ActorBoundary<A, C, H>) -> Self {
        self.within_boundary = within_boundary;
        self
    }

    /// The configuration.
    pub fn cfg(&self) -> &C {
        &self.cfg
    }

    /// The actors, by [`Id`](crate::Id).
    pub fn actor_list(&self) -> &[A] {
        &self.actors
    }
}
