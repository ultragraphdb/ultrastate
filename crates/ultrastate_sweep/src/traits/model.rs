// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A system of states and the actions between them.
//!
//! The trait's design and API follow stateright's `Model`
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

use crate::{CheckerBuilder, Fairness, Property};
use std::hash::Hash;

/// A nondeterministic system: the states it starts in, the actions each state offers, and the
/// state each action leads to. [`Model::checker`] gives a [`CheckerBuilder`] for it.
///
/// A run keeps the path to a discovery as indices into [`Model::init_states`] and
/// [`Model::actions`], and replays it from them; both must give the same values in the same
/// order whenever called with the same arguments.
pub trait Model: Sized {
    /// A state.
    type State;

    /// An action, which leads from a state to the next.
    type Action;

    /// The initial states, in an order that does not change.
    fn init_states(&self) -> Vec<Self::State>;

    /// Appends the actions `state` offers to `actions`, in an order that does not change for
    /// the same `state`.
    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>);

    /// The state `action` leads to from `last_state`; `None` if it leads nowhere, which the
    /// checker counts as an event but not as a step.
    fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State>;

    /// Each action of `last_state` that leads to a next state, with that state.
    fn next_steps(&self, last_state: &Self::State) -> Vec<(Self::Action, Self::State)> {
        // `next_state` takes the action, so a second list gives the one to return.
        let (mut taken, mut offered) = (Vec::new(), Vec::new());
        self.actions(last_state, &mut taken);
        self.actions(last_state, &mut offered);
        let pairs = taken.into_iter().zip(offered);
        pairs
            .filter_map(|(applied, returned)| {
                Some((returned, self.next_state(last_state, applied)?))
            })
            .collect()
    }

    /// The states the actions of `last_state` lead to.
    fn next_states(&self, last_state: &Self::State) -> Vec<Self::State> {
        let mut actions = Vec::new();
        self.actions(last_state, &mut actions);
        (actions.into_iter())
            .filter_map(|action| self.next_state(last_state, action))
            .collect()
    }

    /// The properties to check; by default none.
    fn properties(&self) -> Vec<Property<Self>> {
        Vec::new()
    }

    /// The first property named `name`, if the model has one.
    fn property(&self, name: &str) -> Option<Property<Self>> {
        self.properties()
            .into_iter()
            .find(|property| property.name() == name)
    }

    /// The classes of actions the model declares weakly or strongly fair; by default none.
    ///
    /// Fairness constrains only the `eventually` properties and means what TLA+'s `WF` and
    /// `SF` mean. With no class declared, every loop and every terminal state where an
    /// `eventually` property does not hold is a counterexample: the model is taken to take a
    /// step whenever it can, as TLA+'s `WF_vars(Next)` does. With classes declared, only fair
    /// behaviours count:
    ///
    /// - A behaviour is a loop that repeats for ever, or a path that stops at a state where no
    ///   class is enabled and stutters there, as a TLA+ behaviour may.
    /// - A class is enabled in a state when the model offers an action of the class there that
    ///   leads to a next state, inside the boundary or not.
    /// - A loop is weakly fair to a class if it takes a step of the class or passes a state
    ///   where the class is not enabled; strongly fair, if it takes a step of the class or no
    ///   state of it enables the class.
    ///
    /// A class is a predicate over [`Model::Action`]: an action often carries data, and a class
    /// is usually a family, such as every step of one process. A run with symmetry is not
    /// checked under fairness, as a class per process is not symmetric: its outcome is
    /// [`SweepError::FairnessUnderSymmetry`](crate::SweepError::FairnessUnderSymmetry). A
    /// complete run of a model with an `eventually` property and no fair behaviour fails with
    /// [`SweepError::NoFairBehavior`](crate::SweepError::NoFairBehavior); on a graph explored
    /// whole, that happens only when the boundary cuts off every step of a fair class that stays
    /// enabled.
    fn fairness(&self) -> Vec<Fairness<Self>> {
        Vec::new()
    }

    /// Whether `state` lies within the part of the state space to explore; by default every
    /// state does. A next state outside it is neither visited nor counted as a step.
    fn within_boundary(&self, _state: &Self::State) -> bool {
        true
    }

    /// A [`CheckerBuilder`] for this model.
    fn checker(self) -> CheckerBuilder<Self>
    where
        Self: Send + Sync + 'static,
        Self::State: Hash + Send + Sync,
    {
        CheckerBuilder::new(self)
    }
}
