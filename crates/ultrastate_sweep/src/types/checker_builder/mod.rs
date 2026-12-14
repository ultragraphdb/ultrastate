// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The settings of a run, before it starts.

mod checker_builder_spawn;

use crate::{Model, NoObserver, NoVisitor, Representative};
use std::time::Duration;

/// A function from a state to the representative of its class.
pub(crate) type Representation<S> = fn(&S) -> S;

/// The settings of a run of a [`Model`], from [`Model::checker`]; a run
/// starts with [`CheckerBuilder::spawn_bfs`] or
/// [`CheckerBuilder::spawn_dfs`].
///
/// A run visits every state reachable within the model's boundary, unless
/// it reaches one of the bounds set here; it never ends because each
/// property has a discovery.
#[must_use = "a builder starts no run; call spawn_bfs() or spawn_dfs()"]
pub struct CheckerBuilder<M: Model, V = NoVisitor, O = NoObserver> {
    model: M,
    symmetry: Option<Representation<M::State>>,
    max_states: Option<usize>,
    max_depth: Option<usize>,
    timeout: Option<Duration>,
    threads: usize,
    visitor: Option<V>,
    observer: O,
}

impl<M: Model> CheckerBuilder<M> {
    /// The settings of a run of `model` on one thread, without bounds,
    /// symmetry, visitor or observer.
    pub fn new(model: M) -> Self {
        Self {
            model,
            symmetry: None,
            max_states: None,
            max_depth: None,
            timeout: None,
            threads: 1,
            visitor: None,
            observer: NoObserver,
        }
    }
}

impl<M: Model, V, O> CheckerBuilder<M, V, O> {
    /// Visits one state of each class of states with the same
    /// [`Representative`].
    pub fn symmetry(self) -> Self
    where
        M::State: Representative,
    {
        self.symmetry_fn(Representative::representative)
    }

    /// Visits one state of each class of states that `representative` maps
    /// to the same state.
    pub fn symmetry_fn(self, representative: Representation<M::State>) -> Self {
        Self {
            symmetry: Some(representative),
            ..self
        }
    }

    /// Visits at most `states` states; a run with more to visit ends at
    /// [`Bound::States`](crate::Bound::States).
    pub fn max_states(self, states: usize) -> Self {
        Self {
            max_states: Some(states),
            ..self
        }
    }

    /// Expands no state `depth` steps from an initial state; a run that
    /// leaves a next state of such a state unvisited ends at
    /// [`Bound::Depth`](crate::Bound::Depth). A state's depth is that of the
    /// path by which it was first generated: depth first, or on several
    /// threads, that path need not be a shortest one.
    pub fn max_depth(self, depth: usize) -> Self {
        Self {
            max_depth: Some(depth),
            ..self
        }
    }

    /// Starts no block of states once `timeout` has passed since the start;
    /// a run with states left to visit then ends at
    /// [`Bound::Time`](crate::Bound::Time).
    pub fn timeout(self, timeout: Duration) -> Self {
        Self {
            timeout: Some(timeout),
            ..self
        }
    }

    /// Runs on `threads` threads, at least one.
    pub fn threads(self, threads: usize) -> Self {
        Self {
            threads: threads.max(1),
            ..self
        }
    }

    /// Calls `visitor` with the path to each state visited.
    pub fn visitor<W>(self, visitor: W) -> CheckerBuilder<M, W, O> {
        CheckerBuilder {
            model: self.model,
            symmetry: self.symmetry,
            max_states: self.max_states,
            max_depth: self.max_depth,
            timeout: self.timeout,
            threads: self.threads,
            visitor: Some(visitor),
            observer: self.observer,
        }
    }

    /// Calls `observer` with each state expanded and the actions it offers
    /// ([`ExpansionObserver`](crate::ExpansionObserver)).
    pub fn observer<P>(self, observer: P) -> CheckerBuilder<M, V, P> {
        CheckerBuilder {
            model: self.model,
            symmetry: self.symmetry,
            max_states: self.max_states,
            max_depth: self.max_depth,
            timeout: self.timeout,
            threads: self.threads,
            visitor: self.visitor,
            observer,
        }
    }
}
