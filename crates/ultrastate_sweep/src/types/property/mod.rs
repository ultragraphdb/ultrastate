// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A named predicate on a model's states.

mod property_clone;

use crate::{Expectation, Model};

/// The condition of a property: whether it holds in a state of a model.
pub type Condition<M> = fn(&M, &<M as Model>::State) -> bool;

/// A named predicate, such as "an epoch *sometimes* has no leader" (for
/// which the checker finds an example), "an epoch *always* has at most one
/// leader" (for which it finds a counterexample), or "a proposal is
/// *eventually* accepted" (for which it finds a path from an initial state,
/// ending in a terminal state or a loop, on which the proposal is never
/// accepted).
pub struct Property<M: Model> {
    expectation: Expectation,
    name: &'static str,
    condition: Condition<M>,
}

impl<M: Model> Property<M> {
    /// A property of `expectation`, named `name`, holding where `condition`
    /// does.
    pub fn new(expectation: Expectation, name: &'static str, condition: Condition<M>) -> Self {
        Self {
            expectation,
            name,
            condition,
        }
    }

    /// A safety property: `condition` holds in every reachable state. The
    /// checker looks for a counterexample.
    pub fn always(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Always, name, condition)
    }

    /// A liveness property: every behavior reaches a state where
    /// `condition` holds. The checker looks for a path on which it never
    /// holds that ends in a terminal state, one whose actions lead to no
    /// next state within the boundary, or returns to a state of the path
    /// and so loops forever ([`Path::loop_start`](crate::Path::loop_start)).
    ///
    /// Without fairness, every behavior counts: a loop where an action
    /// stays enabled and is never taken is a counterexample. A model that
    /// declares fairness ([`Model::fairness`]) counts only fair behaviors.
    pub fn eventually(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Eventually, name, condition)
    }

    /// Something possible: `condition` holds in some reachable state. The
    /// checker looks for an example.
    pub fn sometimes(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Sometimes, name, condition)
    }

    /// The property's expectation.
    pub fn expectation(&self) -> Expectation {
        self.expectation
    }

    /// The property's name.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The property's condition.
    pub fn condition(&self) -> Condition<M> {
        self.condition
    }

    /// Whether the condition holds in `state` of `model`.
    pub fn holds(&self, model: &M, state: &M::State) -> bool {
        (self.condition)(model, state)
    }
}
