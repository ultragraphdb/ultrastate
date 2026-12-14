// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::ArmPairs;

/// What [`Obligations::visit_pairs`](crate::Obligations::visit_pairs) visited: the pairs each
/// arm admits, up to the arm of the first failure, and that failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairVisit<F> {
    arms: Vec<ArmPairs>,
    failure: Option<F>,
}

impl<F> PairVisit<F> {
    /// The visit of the pairs of `arms`, in `Step`'s order, which ended at `failure` if given.
    #[must_use]
    pub fn new(arms: Vec<ArmPairs>, failure: Option<F>) -> Self {
        Self { arms, failure }
    }

    /// The pairs of each arm visited, in `Step`'s order; after a failure, the arms up to its
    /// own.
    #[must_use]
    pub fn arms(&self) -> &[ArmPairs] {
        &self.arms
    }

    /// The pairs the arms visited admit.
    #[must_use]
    pub fn admitted(&self) -> u64 {
        self.arms
            .iter()
            .fold(0, |all, arm| all.saturating_add(arm.admitted()))
    }

    /// The first failure the visitor returned, if any.
    #[must_use]
    pub fn failure(&self) -> Option<&F> {
        self.failure.as_ref()
    }

    /// The first failure, taken out.
    #[must_use]
    pub fn into_failure(self) -> Option<F> {
        self.failure
    }
}
