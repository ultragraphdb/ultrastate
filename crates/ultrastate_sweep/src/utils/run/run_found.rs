// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The discoveries of a run.

use crate::utils::entry::Entry;
use crate::utils::fingerprint::fingerprint;
use crate::utils::run::Run;
use crate::{Model, Path, Property, SweepError};
use std::collections::BTreeMap;
use std::hash::Hash;

impl<M> Run<M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// Whether the property at `index` of the model's properties has no discovery yet.
    pub(crate) fn is_open(&self, index: usize) -> bool {
        self.slot(index).is_some_and(|slot| slot.get().is_none())
    }

    /// Records the path to `entry`'s state as the discovery of the property at `index`, unless
    /// it has one.
    pub(crate) fn discover(&self, index: usize, entry: &Entry<M::State>) {
        if self.is_open(index) {
            let path = Path::from_action_indices_to(
                &self.model,
                &entry.trail.indices(),
                fingerprint(&entry.state),
            );
            self.fill(index, path);
        }
    }

    /// Records `path` as the discovery of `property`, unless it has one; records the error
    /// if the path did not replay.
    pub(crate) fn record(
        &self,
        property: &Property<M>,
        path: Result<Path<M::State, M::Action>, SweepError>,
    ) {
        let index = self
            .properties
            .iter()
            .position(|p| p.name() == property.name());
        if let Some(index) = index {
            self.fill(index, path);
        }
    }

    /// Fills the slot of the property at `index` with `path`, unless it is filled, or records
    /// the error `path` is.
    fn fill(&self, index: usize, path: Result<Path<M::State, M::Action>, SweepError>) {
        match (path, self.slot(index)) {
            (Ok(path), Some(slot)) => {
                // A slot filled before keeps its path.
                slot.set(path).unwrap_or(());
            }
            (Ok(_), None) => {}
            (Err(error), _) => self.record_error(error),
        }
    }

    /// The discoveries so far, by property name.
    pub(crate) fn discoveries(&self) -> BTreeMap<&'static str, Path<M::State, M::Action>> {
        (self.properties.iter().enumerate())
            .filter_map(|(index, property)| {
                let path = self.slot(index)?.get()?;
                Some((property.name(), path.clone()))
            })
            .collect()
    }

    /// The discovery of the property named `name`, if it has one.
    pub(crate) fn discovery(&self, name: &str) -> Option<Path<M::State, M::Action>> {
        let index = self.properties.iter().position(|p| p.name() == name)?;
        self.slot(index)?.get().cloned()
    }
}
