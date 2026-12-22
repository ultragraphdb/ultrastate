// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The run of a covering search.

use crate::utils::cover::Cover;
use crate::{Covering, CoveringReport, CoveringSearch, Expectation, SweepError};

impl<M: Covering> CoveringSearch<M>
where
    M::State: Clone,
    M::Action: Clone,
{
    /// Runs the search to its end.
    ///
    /// A violation does not end it: the report names each property violated, with a path.
    ///
    /// # Errors
    ///
    /// - [`SweepError::NotCoverable`] if the model has a `sometimes` or an `eventually` property:
    ///   the states left out may hold the only example, or close the only loop;
    /// - [`SweepError::FairnessUnderCovering`] if the model declares fairness;
    /// - [`SweepError::UnknownProperty`] if [`Covering::preserved`] names no property of the model;
    /// - [`SweepError::Bounded`] if a bound ended the search with states left; its receipt counts
    ///   the states visited;
    /// - [`SweepError::Replay`] if the path to a violation does not replay.
    pub fn run(self) -> Result<CoveringReport<M::State, M::Action>, SweepError> {
        let properties = self.model.properties();
        if let Some(other) = (properties.iter()).find(|p| p.expectation() != Expectation::Always) {
            return Err(SweepError::NotCoverable {
                property: other.name(),
            });
        }
        if !self.model.fairness().is_empty() {
            return Err(SweepError::FairnessUnderCovering);
        }
        let preserved = self.model.preserved();
        let unknown = |name: &&&str| properties.iter().all(|p| p.name() != **name);
        if let Some(&property) = preserved.iter().find(unknown) {
            return Err(SweepError::UnknownProperty { property });
        }
        Cover::new(&self.model, properties, self.max_states, self.timeout).run(&preserved)
    }
}
