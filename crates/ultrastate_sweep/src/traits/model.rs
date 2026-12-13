// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A nondeterministic system: its initial states, its actions and their
//! effect.

use crate::{CheckerBuilder, Fairness, Property};
use std::hash::Hash;

/// A nondeterministic system's evolution: the states it starts in, the
/// actions each state offers, and the state each action leads to.
///
/// [`Model::checker`] starts a [`CheckerBuilder`] for the model. Actor
/// systems implement it through [`ActorModel`](crate::ActorModel).
///
/// A path to a discovery is kept as indices into [`Model::init_states`]
/// and [`Model::actions`], so both must return the same values in the same
/// order whenever called with the same arguments.
pub trait Model: Sized {
    /// The model's states.
    type State;

    /// The actions that lead from a state to the next.
    type Action;

    /// The initial states, in an order that does not vary.
    fn init_states(&self) -> Vec<Self::State>;

    /// Appends to `actions` the actions `state` offers, in an order that
    /// does not vary for the same `state`.
    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>);

    /// The state `action` leads to from `last_state`, or `None` if the
    /// action leaves the state unchanged.
    fn next_state(&self, last_state: &Self::State, action: Self::Action) -> Option<Self::State>;

    /// Each action of `last_state` that leads to a next state, with that
    /// state.
    fn next_steps(&self, last_state: &Self::State) -> Vec<(Self::Action, Self::State)> {
        // The actions are asked for twice: `next_state` consumes one copy.
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        self.actions(last_state, &mut taken);
        self.actions(last_state, &mut kept);
        taken
            .into_iter()
            .zip(kept)
            .filter_map(|(action, kept)| {
                self.next_state(last_state, action)
                    .map(|state| (kept, state))
            })
            .collect()
    }

    /// The states the actions of `last_state` lead to.
    fn next_states(&self, last_state: &Self::State) -> Vec<Self::State> {
        let mut actions = Vec::new();
        self.actions(last_state, &mut actions);
        actions
            .into_iter()
            .filter_map(|action| self.next_state(last_state, action))
            .collect()
    }

    /// The properties to check.
    fn properties(&self) -> Vec<Property<Self>> {
        Vec::new()
    }

    /// The property named `name`, if the model has one.
    fn property(&self, name: &str) -> Option<Property<Self>> {
        self.properties()
            .into_iter()
            .find(|property| property.name() == name)
    }

    /// The classes of actions the model declares weakly or strongly fair;
    /// by default none.
    ///
    /// Fairness constrains only the `eventually` properties and follows
    /// TLA+'s `WF` and `SF`. With no class declared, every loop and every
    /// terminal state where an `eventually` property does not hold is a
    /// counterexample. With classes declared, only fair behaviors count:
    ///
    /// - A behavior is a loop that repeats forever, or a path that stops
    ///   at a state and stutters there forever, which it may wherever no
    ///   class is enabled, as a TLA+ behavior may.
    /// - A class is enabled in a state when the model offers an action of
    ///   the class there with a next state, inside the boundary or not.
    /// - A loop is weakly fair to a class if it takes a step of the class
    ///   or passes a state where the class is not enabled; strongly fair
    ///   if it takes a step of the class or no state of the loop enables
    ///   it.
    ///
    /// With no class declared, the check instead assumes the model always
    /// takes a step it can, as TLA+'s `WF_vars(Next)`: one weak class over
    /// every action gives the same verdicts on a model whose steps stay
    /// within its boundary. A run with symmetry is not
    /// checked under fairness: its outcome is
    /// [`SweepError::FairnessUnderSymmetry`](crate::SweepError::FairnessUnderSymmetry),
    /// because a class per process is not symmetric. A complete run of a
    /// model with an
    /// `eventually` property in which no behavior is fair fails its
    /// outcome with
    /// [`SweepError::NoFairBehavior`](crate::SweepError::NoFairBehavior);
    /// on a graph explored whole this happens only when the boundary cuts
    /// off every step of a fair class that stays enabled.
    ///
    /// A class is a predicate over the model's [`Model::Action`] rather
    /// than a set of action values: an action often carries data (a
    /// message, a timer) and a class is usually a family, such as every
    /// step of one process, as a TLA+ `WF_vars(A)` names an action formula
    /// that many steps satisfy. A predicate needs neither `Eq` nor `Hash`
    /// on the action and is a function pointer, as a property's
    /// [`Condition`](crate::Condition) is.
    fn fairness(&self) -> Vec<Fairness<Self>> {
        Vec::new()
    }

    /// Whether `state` lies within the part of the state space to explore.
    /// A next state outside it is neither visited nor counted as a step.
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
