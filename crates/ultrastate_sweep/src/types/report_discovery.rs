// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A discovery as a reporter receives it.

use crate::{DiscoveryClassification, Model, Path};

/// A discovery: the path to it and whether it is an example or a
/// counterexample.
pub struct ReportDiscovery<M: Model> {
    path: Path<M::State, M::Action>,
    classification: DiscoveryClassification,
}

impl<M: Model> ReportDiscovery<M> {
    /// The discovery at the end of `path`, classified as `classification`.
    pub fn new(path: Path<M::State, M::Action>, classification: DiscoveryClassification) -> Self {
        Self {
            path,
            classification,
        }
    }

    /// The path to the discovery.
    pub fn path(&self) -> &Path<M::State, M::Action> {
        &self.path
    }

    /// Whether the discovery is an example or a counterexample.
    pub fn classification(&self) -> DiscoveryClassification {
        self.classification
    }
}
