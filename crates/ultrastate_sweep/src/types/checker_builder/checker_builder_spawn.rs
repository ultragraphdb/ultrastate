// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run started from its settings.

use crate::utils::settings::{Order, Settings};
use crate::utils::shared::Shared;
use crate::utils::sweep;
use crate::{Checker, CheckerBuilder, CheckerVisitor, ExpansionObserver, Model};
use std::hash::Hash;
use std::sync::Arc;

impl<M, V, O> CheckerBuilder<M, V, O>
where
    M: Model + Send + Sync + 'static,
    M::State: Hash + Clone + Send + Sync + 'static,
    M::Action: Clone + Send + Sync + 'static,
    V: CheckerVisitor<M> + Send + Sync + 'static,
    O: ExpansionObserver<M> + Send + Sync + 'static,
{
    /// Starts a breadth-first run on background threads. With one thread,
    /// the path to each discovery is a shortest one.
    #[must_use = "a run that is dropped stops; call join() or report()"]
    pub fn spawn_bfs(self) -> Checker<M> {
        self.spawn(Order::Breadth)
    }

    /// Starts a depth-first run on background threads. Its frontier is
    /// smaller than a breadth-first run's; its paths are not the shortest.
    #[must_use = "a run that is dropped stops; call join() or report()"]
    pub fn spawn_dfs(self) -> Checker<M> {
        self.spawn(Order::Depth)
    }

    fn spawn(self, order: Order) -> Checker<M> {
        let settings = Settings {
            order,
            symmetry: self.symmetry,
            max_states: self.max_states,
            max_depth: self.max_depth,
            timeout: self.timeout,
            threads: self.threads,
        };
        let shared = Arc::new(Shared::new(self.model, settings));
        let handles = sweep::spawn(&shared, self.visitor, self.observer);
        Checker::new(shared, handles)
    }
}
