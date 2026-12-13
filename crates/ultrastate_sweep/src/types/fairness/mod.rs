// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A class of actions that a behavior must take when they stay enabled.

mod fairness_clone;

use crate::{Model, Strength};

/// Whether an action of a model belongs to a fairness class, given the
/// class's index.
pub type ActionClass<M> = fn(&M, usize, &<M as Model>::Action) -> bool;

/// A class of actions declared weakly or strongly fair by
/// [`Model::fairness`].
///
/// The class holds the actions for which its [`ActionClass`] predicate is
/// true. The predicate receives the class's index, so that one function
/// defines a family of classes, such as one class per process, without a
/// closure.
///
/// The class is *enabled* in a state when an action of the class leads
/// from that state to a next state, inside the model's boundary or not.
/// The class is *taken* by a step whose action belongs to it.
pub struct Fairness<M: Model> {
    strength: Strength,
    name: &'static str,
    index: usize,
    class: ActionClass<M>,
}

impl<M: Model> Fairness<M> {
    /// A class of `strength`, named `name`, holding the actions for which
    /// `class` is true when given `index`.
    pub fn new(
        strength: Strength,
        name: &'static str,
        index: usize,
        class: ActionClass<M>,
    ) -> Self {
        Self {
            strength,
            name,
            index,
            class,
        }
    }

    /// A weakly fair class: a loop that enables it in each of its states
    /// takes one of its actions.
    pub fn weak(name: &'static str, index: usize, class: ActionClass<M>) -> Self {
        Self::new(Strength::Weak, name, index, class)
    }

    /// A strongly fair class: a loop that enables it in any of its states
    /// takes one of its actions.
    pub fn strong(name: &'static str, index: usize, class: ActionClass<M>) -> Self {
        Self::new(Strength::Strong, name, index, class)
    }

    /// The class's strength.
    pub fn strength(&self) -> Strength {
        self.strength
    }

    /// The class's name.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The index passed to the class's predicate.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The class's predicate.
    pub fn class(&self) -> ActionClass<M> {
        self.class
    }

    /// Whether `action` of `model` belongs to the class.
    pub fn includes(&self, model: &M, action: &M::Action) -> bool {
        (self.class)(model, self.index, action)
    }
}
