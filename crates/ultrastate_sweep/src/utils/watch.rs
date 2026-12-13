// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The clock and abort check of the passes that run after the search.

use crate::utils::shared::Shared;
use crate::{Bound, Model};
use std::hash::Hash;
use std::time::{Duration, Instant};

/// The steps between two looks at the clock and at whether the run was
/// aborted.
const BLOCK: usize = 1_024;

/// Counts the steps of a pass and, every [`BLOCK`] steps, tells whether
/// the pass must stop.
pub(crate) struct Watch<'a, M: Model> {
    shared: &'a Shared<M>,
    deadline: Option<(Instant, Duration)>,
    steps: usize,
}

impl<'a, M> Watch<'a, M>
where
    M: Model,
    M::State: Hash + Clone,
    M::Action: Clone,
{
    /// A watch over the run `shared`, its deadline the run's start plus its
    /// time bound.
    pub(crate) fn new(shared: &'a Shared<M>) -> Self {
        let deadline = shared
            .settings
            .timeout
            .map(|timeout| (shared.started + timeout, timeout));
        Self {
            shared,
            deadline,
            steps: 0,
        }
    }

    /// Counts a step; on every [`BLOCK`]th, whether the pass must stop: the
    /// run was aborted, or its deadline passed, which stops the run at its
    /// time bound.
    pub(crate) fn tick(&mut self) -> bool {
        self.steps += 1;
        if !self.steps.is_multiple_of(BLOCK) {
            return false;
        }
        if self.shared.broker.aborted() {
            return true;
        }
        match self.deadline {
            Some((deadline, timeout)) if Instant::now() >= deadline => {
                self.shared.broker.stop(Bound::Time(timeout));
                true
            }
            _ => false,
        }
    }
}
