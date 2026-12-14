// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An observer of every state the checker expands.

use crate::Model;

/// Called once for each state the checker expands, with the actions the state offers, before
/// the checker applies them. A state at the depth bound is not expanded and not observed.
///
/// The checker calls it from each of its threads, so a state is observed once, by one thread.
/// Unlike a [`CheckerVisitor`](crate::CheckerVisitor), it is given the state and its actions
/// rather than a path, which the checker would have to replay.
///
/// Implemented by every `Fn(&M::State, &[M::Action])`.
pub trait ExpansionObserver<M: Model> {
    /// Observes `state`, about to be expanded, and `actions`, which it offers, in the order the
    /// checker applies them.
    fn expanded(&self, model: &M, state: &M::State, actions: &[M::Action]);
}

impl<M, F> ExpansionObserver<M> for F
where
    M: Model,
    F: Fn(&M::State, &[M::Action]),
{
    fn expanded(&self, _: &M, state: &M::State, actions: &[M::Action]) {
        self(state, actions);
    }
}
