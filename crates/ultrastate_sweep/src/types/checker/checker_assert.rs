// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A run's discoveries held to its properties' expectations.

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
    /// The counts of a run that found no counterexample, visited every state within its bounds,
    /// and found an example of each `sometimes` property.
    ///
    /// # Errors
    ///
    /// [`SweepError::Discovered`] for the first property, in the model's order, with a
    /// counterexample; else the error of [`Checker::outcome`]; else
    /// [`SweepError::NotDiscovered`] for the first `sometimes` property without an example.
    pub fn assert_properties(&self) -> Result<Receipt, SweepError> {
        let properties = self.model().properties();
        let failed = (properties.iter())
            .filter(|property| property.expectation().discovery_is_failure())
            .find_map(|property| Some((property, self.discovery(property.name())?)));
        if let Some((property, path)) = failed {
            return Err(discovered(property.name(), property.expectation(), &path));
        }
        let receipt = self.outcome()?;
        let missing = properties.iter().find(|property| {
            property.expectation() == Expectation::Sometimes
                && self.discovery(property.name()).is_none()
        });
        match missing {
            Some(property) => Err(SweepError::NotDiscovered {
                property: property.name(),
            }),
            None => Ok(receipt),
        }
    }

    /// The discovery of the property named `name`.
    ///
    /// # Errors
    ///
    /// Without a discovery: the error of [`Checker::outcome`]; else
    /// [`SweepError::UnknownProperty`] if the model has no such property; else
    /// [`SweepError::NotDiscovered`].
    pub fn assert_any_discovery(
        &self,
        name: &'static str,
    ) -> Result<Path<M::State, M::Action>, SweepError> {
        if let Some(path) = self.discovery(name) {
            return Ok(path);
        }
        let _: Receipt = self.outcome()?;
        match self.model().property(name) {
            Some(_) => Err(SweepError::NotDiscovered { property: name }),
            None => Err(SweepError::UnknownProperty { property: name }),
        }
    }

    /// That the run visited every state within its bounds and found no discovery of the
    /// property named `name`.
    ///
    /// # Errors
    ///
    /// [`SweepError::Discovered`] if it has one; else the error of [`Checker::outcome`]; else
    /// [`SweepError::UnknownProperty`] if the model has no such property.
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

    /// That `actions`, taken from some initial state, are a discovery of the property named
    /// `name`, and that the run found one. For `always` the path ends where the property fails,
    /// for `sometimes` where it holds. For `eventually` the property holds nowhere on the path,
    /// and the path ends at a terminal state (no action leads to a next state within the
    /// boundary) or at a state it passed before, or, with fairness, at a state that enables no
    /// class; with fairness, its end is fair as well ([`Model::fairness`]).
    ///
    /// # Errors
    ///
    /// The error of [`Checker::assert_any_discovery`]; [`SweepError::InvalidDiscovery`] if
    /// `actions` are a discovery from no initial state.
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
        let mut reasons = Vec::new();
        for init_state in model.init_states() {
            let Some(path) = Path::from_actions(model, init_state, actions) else {
                continue;
            };
            let last = path.last_state();
            let valid = match property.expectation() {
                Expectation::Always => !property.holds(model, last),
                Expectation::Sometimes => property.holds(model, last),
                Expectation::Eventually => self.never_reaches(&property, path, &mut reasons),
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
        let found = format!("{:?}", found.into_actions());
        Err(SweepError::InvalidDiscovery {
            property: name,
            reason,
            found,
        })
    }

    /// Whether `path` is a counterexample to the `eventually` property `property`; notes in
    /// `reasons` why not.
    fn never_reaches(
        &self,
        property: &crate::Property<M>,
        path: Path<M::State, M::Action>,
        reasons: &mut Vec<&'static str>,
    ) -> bool {
        let model = self.model();
        let fairness = model.fairness();
        let last = path.last_state();
        let terminal =
            (model.next_steps(last).iter()).all(|(_, next)| !model.within_boundary(next));
        let loops = path.steps().iter().any(|(state, _)| state == last);
        let rests = stutters(model, &fairness, last);
        let fair = fairness.is_empty() || ends_fairly(model, &fairness, &path);
        if (terminal || loops) && !fair {
            reasons.push("incorrect counterexample is unfair");
        }
        let reached = path
            .into_states()
            .iter()
            .any(|state| property.holds(model, state));
        if reached {
            reasons.push("incorrect counterexample satisfies eventually property");
        }
        if !terminal && !loops && !rests {
            reasons.push("incorrect counterexample is nonterminal and does not loop");
        }
        !reached && (terminal || loops || rests) && fair
    }
}

/// The error for a discovery, at the end of `path`, of the property `name` of `expectation`.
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
