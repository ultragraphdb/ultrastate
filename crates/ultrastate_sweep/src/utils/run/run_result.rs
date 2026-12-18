// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run's error, counts and the bound that ended it.

use crate::utils::end::End;
use crate::utils::run::Run;
use crate::{Bound, Model, Path, Receipt, SweepError};
use std::hash::Hash;
use std::sync::atomic::Ordering;
use std::sync::{OnceLock, PoisonError};
use std::time::Duration;

impl<M> Run<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// The discovery slot of the property at `index`.
    pub(super) fn slot(&self, index: usize) -> Option<&OnceLock<Path<M::State, M::Action>>> {
        self.found.get(*self.slot_of.get(index)?)
    }

    /// Records `error`, unless one is recorded, and aborts the search.
    pub(crate) fn record_error(&self, error: SweepError) {
        let mut slot = self.error.lock().unwrap_or_else(PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(error);
        }
        drop(slot);
        self.pool.abort();
    }

    /// The error recorded, if any.
    pub(crate) fn error(&self) -> Option<SweepError> {
        self.error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Whether the fairness check found no fair behaviour.
    pub(crate) fn no_fair_behavior(&self) -> bool {
        self.no_fair_behavior.load(Ordering::Relaxed)
    }

    /// The counts so far, `elapsed` the time taken.
    pub(crate) fn receipt(&self, elapsed: Duration) -> Receipt {
        Receipt::new(
            self.visited.load(Ordering::Relaxed),
            self.events.load(Ordering::Relaxed),
            self.steps.load(Ordering::Relaxed),
            self.depth.load(Ordering::Relaxed),
            elapsed,
        )
    }

    /// The bound that ended the run: the bound its search was stopped at, else the depth bound
    /// if a state cut off there was never generated; `None` for a run that no bound ended.
    pub(crate) fn bound(&self) -> Option<Bound> {
        if let End::Stopped(bound) = self.pool.end() {
            return Some(bound);
        }
        let depth = self.plan.max_depth?;
        self.cut
            .iter()
            .any(|key| !self.generated.contains(key.key()))
            .then_some(Bound::Depth(depth))
    }
}
