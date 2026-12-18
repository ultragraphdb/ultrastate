// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A named predicate on a model's states, and what the checker looks for in it.
//!
//! Properties follow stateright's `Property` (<https://github.com/stateright/stateright>); this
//! implementation is UltraState's own.

mod property_clone;

use crate::{Expectation, Model};

/// Whether a property holds in a state of a model.
pub type Condition<M> = fn(&M, &<M as Model>::State) -> bool;

/// A condition with a name and an [`Expectation`]: *always* (the checker looks for a reachable
/// state where it fails), *sometimes* (for one where it holds), or *eventually* (for a behaviour
/// on which it never holds).
pub struct Property<M: Model> {
    name: &'static str,
    expectation: Expectation,
    condition: Condition<M>,
}

impl<M: Model> Property<M> {
    /// The property `name` of `expectation`, holding where `condition` does.
    pub fn new(expectation: Expectation, name: &'static str, condition: Condition<M>) -> Self {
        Self {
            name,
            expectation,
            condition,
        }
    }

    /// A safety property: `condition` holds in every reachable state. A discovery is a path to
    /// a state where it fails.
    pub fn always(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Always, name, condition)
    }

    /// A liveness property: every behaviour reaches a state where `condition` holds. A
    /// discovery is a path on which it never holds that ends at a terminal state, one whose
    /// actions lead to no next state within the boundary, or returns to a state it passed and
    /// so loops for ever ([`Path::loop_start`](crate::Path::loop_start)).
    ///
    /// Without fairness every behaviour counts, so a loop that never takes an action enabled
    /// throughout is a discovery; a model that declares fairness ([`Model::fairness`]) counts
    /// only fair behaviours.
    pub fn eventually(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Eventually, name, condition)
    }

    /// A possibility: `condition` holds in some reachable state. A discovery is a path to one.
    pub fn sometimes(name: &'static str, condition: Condition<M>) -> Self {
        Self::new(Expectation::Sometimes, name, condition)
    }

    /// What the checker looks for.
    pub fn expectation(&self) -> Expectation {
        self.expectation
    }

    /// The name.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The condition.
    pub fn condition(&self) -> Condition<M> {
        self.condition
    }

    /// Whether the condition holds in `state` of `model`.
    pub fn holds(&self, model: &M, state: &M::State) -> bool {
        (self.condition)(model, state)
    }
}
