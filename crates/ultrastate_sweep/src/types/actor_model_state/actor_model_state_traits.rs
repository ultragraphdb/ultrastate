// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! An actor model state cloned, written out, compared, hashed and reduced
//! by symmetry. Written by hand, so that they bound only the actor's
//! associated types and the history, not the actor type itself.

use crate::{Actor, ActorModelState, Id, Representative, Rewrite, RewritePlan};
use std::fmt::{self, Debug, Formatter};
use std::hash::{Hash, Hasher};

impl<A: Actor, H: Clone> Clone for ActorModelState<A, H> {
    fn clone(&self) -> Self {
        ActorModelState {
            actor_states: self.actor_states.clone(),
            history: self.history.clone(),
            timers_set: self.timers_set.clone(),
            random_choices: self.random_choices.clone(),
            network: self.network.clone(),
            crashed: self.crashed.clone(),
            actor_storages: self.actor_storages.clone(),
        }
    }
}

impl<A: Actor, H: Debug> Debug for ActorModelState<A, H> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("ActorModelState")
            .field("actor_states", &self.actor_states)
            .field("history", &self.history)
            .field("timers_set", &self.timers_set)
            .field("random_choices", &self.random_choices)
            .field("network", &self.network)
            .field("crashed", &self.crashed)
            .field("storages", &self.actor_storages)
            .finish()
    }
}

impl<A, H> Eq for ActorModelState<A, H>
where
    A: Actor,
    A::State: Eq,
    H: Eq,
{
}

impl<A: Actor, H: Hash> Hash for ActorModelState<A, H> {
    fn hash<S: Hasher>(&self, state: &mut S) {
        self.actor_states.hash(state);
        self.history.hash(state);
        self.timers_set.hash(state);
        self.random_choices.hash(state);
        self.network.hash(state);
        self.crashed.hash(state);
        self.actor_storages.hash(state);
    }
}

impl<A: Actor, H: PartialEq> PartialEq for ActorModelState<A, H> {
    fn eq(&self, other: &Self) -> bool {
        self.actor_states == other.actor_states
            && self.history == other.history
            && self.timers_set == other.timers_set
            && self.random_choices == other.random_choices
            && self.network == other.network
            && self.crashed == other.crashed
            && self.actor_storages == other.actor_storages
    }
}

impl<A, H> Representative for ActorModelState<A, H>
where
    A: Actor,
    A::Msg: Rewrite<Id>,
    A::State: Ord + Rewrite<Id>,
    A::Random: Rewrite<Id>,
    A::Storage: Rewrite<Id>,
    H: Rewrite<Id>,
{
    /// The state with the actors sorted by state, and every identifier
    /// renamed to match.
    fn representative(&self) -> Self {
        let plan = RewritePlan::from_values_to_sort(&self.actor_states);
        Self {
            actor_states: plan.reindex(&self.actor_states),
            network: self.network.rewrite(&plan),
            timers_set: plan.reindex(&self.timers_set),
            random_choices: plan.reindex(&self.random_choices),
            crashed: plan.reindex(&self.crashed),
            actor_storages: plan.reindex(&self.actor_storages),
            history: self.history.rewrite(&plan),
        }
    }
}
