// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run's discoveries checked against its properties' expectations.

use crate::utils::fair::{ends_fairly, stutters};
use crate::{Checker, DiscoveryClassification, Expectation, Model, Path, Receipt, SweepError};
use std::fmt::Debug;
use std::hash::Hash;

impl<M> Checker<M>
where
    M: Model,
    M::State: Hash + Clone + Debug + PartialEq,
    M::Action: Clone + Debug + PartialEq,
{
    /// The counts of a run that found no counterexample, visited every state
    /// within its bounds, and found an example of each `sometimes`
    /// property.
    ///
    /// # Errors
    ///
    /// [`SweepError::Discovered`] for a counterexample; the error of
    /// [`Checker::outcome`]; [`SweepError::NotDiscovered`] for a
    /// `sometimes` property without an example.
    pub fn assert_properties(&self) -> Result<Receipt, SweepError> {
        let properties = self.model().properties();
        for property in &properties {
            if property.expectation().discovery_is_failure() {
                if let Some(path) = self.discovery(property.name()) {
                    return Err(discovered(property.name(), property.expectation(), &path));
                }
            }
        }
        let receipt = self.outcome()?;
        for property in &properties {
            if property.expectation() == Expectation::Sometimes
                && self.discovery(property.name()).is_none()
            {
                return Err(SweepError::NotDiscovered {
                    property: property.name(),
                });
            }
        }
        Ok(receipt)
    }

    /// The discovery of the property named `name`.
    ///
    /// # Errors
    ///
    /// Without a discovery: the error of [`Checker::outcome`];
    /// [`SweepError::UnknownProperty`] if the model has no such property;
    /// else [`SweepError::NotDiscovered`].
    pub fn assert_any_discovery(
        &self,
        name: &'static str,
    ) -> Result<Path<M::State, M::Action>, SweepError> {
        if let Some(path) = self.discovery(name) {
            return Ok(path);
        }
        let _: Receipt = self.outcome()?;
        if self.model().property(name).is_none() {
            return Err(SweepError::UnknownProperty { property: name });
        }
        Err(SweepError::NotDiscovered { property: name })
    }

    /// That a run visited every state within its bounds and found no
    /// discovery of the property named `name`.
    ///
    /// # Errors
    ///
    /// [`SweepError::Discovered`] if there is a discovery; else the error of
    /// [`Checker::outcome`]; else [`SweepError::UnknownProperty`] if the
    /// model has no such property.
    pub fn assert_no_discovery(&self, name: &'static str) -> Result<(), SweepError> {
        let property = self.model().property(name);
        if let (Some(property), Some(path)) = (&property, self.discovery(name)) {
            return Err(discovered(name, property.expectation(), &path));
        }
        let _: Receipt = self.outcome()?;
        match property {
            Some(_) => Ok(()),
            None => Err(SweepError::UnknownProperty { property: name }),
        }
    }

    /// That `actions`, taken from an initial state, are a discovery of the
    /// property named `name`, and that the run found a discovery of it. A
    /// counterexample to an `eventually` property passes no state where it
    /// holds and either ends in a terminal state, one where no action leads
    /// to a next state within the boundary, or returns to a state of the
    /// path, equal to its last. If the model declares fairness, it ends
    /// fairly: in a terminal state that enables no class, or in a loop that
    /// takes each class it enables in every state (weak) or in any state
    /// (strong).
    ///
    /// # Errors
    ///
    /// The error of [`Checker::assert_any_discovery`];
    /// [`SweepError::UnknownProperty`]; [`SweepError::InvalidDiscovery`] if
    /// `actions` are no discovery from any initial state.
    pub fn assert_discovery(
        &self,
        name: &'static str,
        actions: &[M::Action],
    ) -> Result<(), SweepError> {
        let found = self.assert_any_discovery(name)?;
        let model = self.model();
        let property = model
            .property(name)
            .ok_or(SweepError::UnknownProperty { property: name })?;
        let fairness = model.fairness();
        let mut reasons = Vec::new();
        for init_state in model.init_states() {
            let Some(path) = Path::from_actions(model, init_state, actions) else {
                continue;
            };
            let valid = match property.expectation() {
                Expectation::Always => !property.holds(model, path.last_state()),
                Expectation::Sometimes => property.holds(model, path.last_state()),
                Expectation::Eventually => {
                    let terminal = model
                        .next_steps(path.last_state())
                        .iter()
                        .all(|(_, next)| !model.within_boundary(next));
                    let loops = path
                        .steps()
                        .iter()
                        .any(|(state, _)| state == path.last_state());
                    let stutters = stutters(model, &fairness, path.last_state());
                    let fair = fairness.is_empty() || ends_fairly(model, &fairness, &path);
                    if (terminal || loops) && !fair {
                        reasons.push("incorrect counterexample is unfair");
                    }
                    let states = path.into_states();
                    let satisfied = states.iter().any(|state| property.holds(model, state));
                    if satisfied {
                        reasons.push("incorrect counterexample satisfies eventually property");
                    }
                    if !terminal && !loops && !stutters {
                        reasons.push("incorrect counterexample is nonterminal and does not loop");
                    }
                    !satisfied && (terminal || loops || stutters) && fair
                }
            };
            if valid {
                return Ok(());
            }
        }
        let reason = if reasons.is_empty() {
            String::new()
        } else {
            format!(" ({})", reasons.join("; "))
        };
        Err(SweepError::InvalidDiscovery {
            property: name,
            reason,
            found: format!("{:?}", found.into_actions()),
        })
    }
}

/// The error for a discovery of `name`, of `expectation`, at the end of
/// `path`.
fn discovered<S: Debug, A: Debug>(
    name: &'static str,
    expectation: Expectation,
    path: &Path<S, A>,
) -> SweepError {
    SweepError::Discovered {
        property: name,
        classification: DiscoveryClassification::from(expectation),
        path: format!("{path}Last state: {:?}", path.last_state()),
    }
}
