// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run of the checker: its threads, its counts, its discoveries and its
//! outcome.

mod checker_assert;
mod checker_drop;
mod checker_report;

use crate::utils::panic_message::panic_message;
use crate::utils::shared::Shared;
use crate::{DiscoveryClassification, Model, Path, Receipt, SweepError};
use std::collections::BTreeMap;
use std::hash::Hash;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// A run of the checker, started by
/// [`CheckerBuilder::spawn_bfs`](crate::CheckerBuilder::spawn_bfs) or
/// [`CheckerBuilder::spawn_dfs`](crate::CheckerBuilder::spawn_dfs).
///
/// The run ends when its frontier is empty, or when it reaches a bound.
/// [`Checker::outcome`] tells the two apart. Dropping a run that has not
/// ended stops it.
pub struct Checker<M: Model> {
    shared: Arc<Shared<M>>,
    handles: Vec<JoinHandle<()>>,
    elapsed: Option<Duration>,
}

impl<M> Checker<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// The run `shared` on the threads of `handles`.
    pub(crate) fn new(shared: Arc<Shared<M>>, handles: Vec<JoinHandle<()>>) -> Self {
        Self {
            shared,
            handles,
            elapsed: None,
        }
    }

    /// The model checked.
    pub fn model(&self) -> &M {
        &self.shared.model
    }

    /// Waits for the run to end. A thread that panicked fails the outcome
    /// with [`SweepError::Panicked`].
    #[must_use]
    pub fn join(mut self) -> Self {
        for handle in std::mem::take(&mut self.handles) {
            if let Err(payload) = handle.join() {
                self.shared.record_error(SweepError::Panicked {
                    message: panic_message(payload.as_ref()),
                });
            }
        }
        if self.elapsed.is_none() {
            self.elapsed = Some(self.shared.started.elapsed());
        }
        self
    }

    /// Whether every thread of the run has ended.
    pub fn is_done(&self) -> bool {
        self.handles.iter().all(JoinHandle::is_finished)
    }

    /// The counts so far; final once the run is joined.
    pub fn receipt(&self) -> Receipt {
        let elapsed = self
            .elapsed
            .unwrap_or_else(|| self.shared.started.elapsed());
        self.shared.receipt(elapsed)
    }

    /// The counts of a joined run that visited every state within its
    /// bounds.
    ///
    /// # Errors
    ///
    /// [`SweepError::Running`] if the run is not joined;
    /// [`SweepError::Panicked`] or [`SweepError::Replay`] if it failed;
    /// [`SweepError::FairnessUnderSymmetry`] if the model declares fairness
    /// and the run uses symmetry; [`SweepError::Bounded`] naming the bound
    /// if it ended with states
    /// left unvisited; [`SweepError::NoFairBehavior`] if the model declares
    /// fairness and an `eventually` property, and no behavior is fair.
    pub fn outcome(&self) -> Result<Receipt, SweepError> {
        if self.elapsed.is_none() {
            return Err(SweepError::Running);
        }
        if let Some(error) = self.shared.error() {
            return Err(error);
        }
        if !self.shared.fairness.is_empty() && self.shared.settings.symmetry.is_some() {
            return Err(SweepError::FairnessUnderSymmetry);
        }
        let receipt = self.receipt();
        if let Some(bound) = self.shared.bound() {
            return Err(SweepError::Bounded { bound, receipt });
        }
        if self.shared.no_fair_behavior.load(Ordering::Relaxed) {
            return Err(SweepError::NoFairBehavior { receipt });
        }
        Ok(receipt)
    }

    /// The discoveries so far, by property name.
    pub fn discoveries(&self) -> BTreeMap<&'static str, Path<M::State, M::Action>> {
        self.shared
            .discoveries
            .iter()
            .map(|entry| (*entry.key(), entry.value().clone()))
            .collect()
    }

    /// The discovery of the property named `name`, if there is one.
    pub fn discovery(&self, name: &str) -> Option<Path<M::State, M::Action>> {
        self.shared
            .discoveries
            .get(name)
            .map(|entry| entry.value().clone())
    }

    /// Whether a discovery of the property named `name` is an example or a
    /// counterexample; `None` if the model has no such property.
    pub fn discovery_classification(&self, name: &str) -> Option<DiscoveryClassification> {
        self.shared
            .properties
            .iter()
            .find(|property| property.name() == name)
            .map(|property| DiscoveryClassification::from(property.expectation()))
    }
}
