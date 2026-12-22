// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The settings of a search that leaves covered states out.

mod covering_search_run;

use crate::Covering;
use std::time::Duration;

/// A search of a [`Covering`] model that keeps, of the states of equal control, only those that no
/// other kept state covers.
///
/// It serves a model too large for a full run. Under the conditions [`Covering`] states, every
/// reachable state is covered by a kept one, so a property that is preserved and holds in the kept
/// states holds in all. Every kept state is reachable, so a violation found is one of the model,
/// whatever the property.
///
/// The search expands a state of the largest [`Covering::rank`] first, on the calling thread. It compares controls whole, never by a
/// fingerprint, so no collision drops a state. A panic in the model unwinds to the caller.
#[must_use = "a search starts with run()"]
pub struct CoveringSearch<M: Covering> {
    model: M,
    max_states: Option<usize>,
    timeout: Option<Duration>,
}

impl<M: Covering> CoveringSearch<M> {
    /// A search of `model` without bounds.
    pub fn new(model: M) -> Self {
        Self {
            model,
            max_states: None,
            timeout: None,
        }
    }

    /// Visits at most `states` states: those no kept state covered when they were reached, whether
    /// or not a later one did. A search with more to visit ends at
    /// [`Bound::States`](crate::Bound::States).
    pub fn max_states(mut self, states: usize) -> Self {
        self.max_states = Some(states);
        self
    }

    /// Expands no state once `timeout` has passed since the start; a search with states left then
    /// ends at [`Bound::Time`](crate::Bound::Time).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
}
