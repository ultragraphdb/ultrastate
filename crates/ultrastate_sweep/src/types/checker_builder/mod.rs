// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a run is asked to do, before it starts.
//!
//! The builder's design and API follow stateright's `CheckerBuilder`
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

mod checker_builder_spawn;

use crate::utils::plan::Representation;
use crate::{Model, NoObserver, Representative};
use std::time::Duration;

/// The settings of a run of a [`Model`], from [`Model::checker`] or [`CheckerBuilder::new`];
/// [`CheckerBuilder::spawn_bfs`] or [`CheckerBuilder::spawn_dfs`] starts it.
///
/// A run visits every state reachable within the model's boundary, unless it reaches one of
/// the bounds set here; it never ends because each property has a discovery.
#[must_use = "a builder starts no run; call spawn_bfs() or spawn_dfs()"]
pub struct CheckerBuilder<M: Model, O = NoObserver> {
    model: M,
    symmetry: Option<Representation<M::State>>,
    max_states: Option<usize>,
    max_depth: Option<usize>,
    timeout: Option<Duration>,
    threads: usize,
    observer: O,
}

impl<M: Model> CheckerBuilder<M> {
    /// A run of `model` on one thread, without bounds, symmetry or observer.
    pub fn new(model: M) -> Self {
        Self {
            model,
            symmetry: None,
            max_states: None,
            max_depth: None,
            timeout: None,
            threads: 1,
            observer: NoObserver,
        }
    }
}

impl<M: Model, O> CheckerBuilder<M, O> {
    /// Visits one state of each class of states with the same [`Representative`].
    pub fn symmetry(self) -> Self
    where
        M::State: Representative,
    {
        self.symmetry_fn(Representative::representative)
    }

    /// Visits one state of each class of states that `representative` maps to the same state.
    pub fn symmetry_fn(mut self, representative: fn(&M::State) -> M::State) -> Self {
        self.symmetry = Some(representative);
        self
    }

    /// Visits at most `states` states; a run with more to visit ends at
    /// [`Bound::States`](crate::Bound::States).
    pub fn max_states(mut self, states: usize) -> Self {
        self.max_states = Some(states);
        self
    }

    /// Expands no state `depth` steps from an initial state; a run that leaves a next state of
    /// such a state unvisited ends at [`Bound::Depth`](crate::Bound::Depth). A state's depth is
    /// that of the path that first generated it: breadth first, on any number of threads, a
    /// shortest one; depth first, the path the search followed.
    pub fn max_depth(mut self, depth: usize) -> Self {
        self.max_depth = Some(depth);
        self
    }

    /// Starts no block of states once `timeout` has passed since the start; a run with states
    /// left then ends at [`Bound::Time`](crate::Bound::Time).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Runs on `threads` threads, at least one.
    pub fn threads(mut self, threads: usize) -> Self {
        self.threads = threads.max(1);
        self
    }

    /// Shows `observer` each state expanded, with the actions it offers
    /// ([`ExpansionObserver`](crate::ExpansionObserver)).
    pub fn observer<P>(self, observer: P) -> CheckerBuilder<M, P> {
        CheckerBuilder {
            model: self.model,
            symmetry: self.symmetry,
            max_states: self.max_states,
            max_depth: self.max_depth,
            timeout: self.timeout,
            threads: self.threads,
            observer,
        }
    }
}
