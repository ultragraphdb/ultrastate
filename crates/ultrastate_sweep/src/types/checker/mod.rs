// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run of the model checker.
//!
//! The checker's design and API follow stateright's `Checker`
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

mod checker_assert;
mod checker_drop;

use crate::utils::panic_message::panic_message;
use crate::utils::run::Run;
use crate::{DiscoveryClassification, Model, Path, Receipt, SweepError};
use std::collections::BTreeMap;
use std::hash::Hash;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

/// A run of the checker, started by
/// [`CheckerBuilder::spawn_bfs`](crate::CheckerBuilder::spawn_bfs) or
/// [`CheckerBuilder::spawn_dfs`](crate::CheckerBuilder::spawn_dfs).
///
/// The run ends when every state within its bounds is visited, or when it reaches a bound;
/// [`Checker::outcome`] tells which. Dropping a run that was not joined stops it.
pub struct Checker<M: Model> {
    run: Arc<Run<M>>,
    threads: Vec<JoinHandle<()>>,
    /// The time the run took, once joined.
    took: Option<Duration>,
}

impl<M> Checker<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// The run `run`, on `threads`.
    pub(crate) fn new(run: Arc<Run<M>>, threads: Vec<JoinHandle<()>>) -> Self {
        Self {
            run,
            threads,
            took: None,
        }
    }

    /// The model checked.
    pub fn model(&self) -> &M {
        &self.run.model
    }

    /// Waits for the run to end. A thread that panicked fails the outcome with
    /// [`SweepError::Panicked`].
    #[must_use]
    pub fn join(mut self) -> Self {
        for thread in std::mem::take(&mut self.threads) {
            if let Err(payload) = thread.join() {
                let message = panic_message(payload.as_ref());
                self.run.record_error(SweepError::Panicked { message });
            }
        }
        if self.took.is_none() {
            self.took = Some(self.run.started.elapsed());
        }
        self
    }

    /// Whether every thread of the run has ended.
    pub fn is_done(&self) -> bool {
        self.threads.iter().all(JoinHandle::is_finished)
    }

    /// The counts so far; final once the run is joined.
    pub fn receipt(&self) -> Receipt {
        let elapsed = self.took.unwrap_or_else(|| self.run.started.elapsed());
        self.run.receipt(elapsed)
    }

    /// The counts of a joined run that visited every state within its bounds.
    ///
    /// # Errors
    ///
    /// [`SweepError::Running`] if the run is not joined; [`SweepError::Panicked`] or
    /// [`SweepError::Replay`] if it failed; [`SweepError::FairnessUnderSymmetry`] if the model
    /// declares fairness and the run uses symmetry; [`SweepError::Bounded`] naming the bound
    /// if it ended with states left unvisited; [`SweepError::NoFairBehavior`] if the model
    /// declares fairness and an `eventually` property, and no behaviour is fair.
    pub fn outcome(&self) -> Result<Receipt, SweepError> {
        if self.took.is_none() {
            return Err(SweepError::Running);
        }
        if let Some(error) = self.run.error() {
            return Err(error);
        }
        if !self.run.fairness.is_empty() && self.run.uses_symmetry() {
            return Err(SweepError::FairnessUnderSymmetry);
        }
        let receipt = self.receipt();
        if let Some(bound) = self.run.bound() {
            return Err(SweepError::Bounded { bound, receipt });
        }
        if self.run.no_fair_behavior() {
            return Err(SweepError::NoFairBehavior { receipt });
        }
        Ok(receipt)
    }

    /// The discoveries so far, by property name.
    pub fn discoveries(&self) -> BTreeMap<&'static str, Path<M::State, M::Action>> {
        self.run.discoveries()
    }

    /// The discovery of the property named `name`, if it has one.
    pub fn discovery(&self, name: &str) -> Option<Path<M::State, M::Action>> {
        self.run.discovery(name)
    }

    /// Whether a discovery of the property named `name` is an example or a counterexample;
    /// `None` if the model has no property of that name.
    pub fn discovery_classification(&self, name: &str) -> Option<DiscoveryClassification> {
        (self.run.properties.iter())
            .find(|property| property.name() == name)
            .map(|property| DiscoveryClassification::from(property.expectation()))
    }
}
