// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its
// `replay_broken`), Apache-2.0.

//! What a list of answers came to, replayed as an ordinary test.

use crate::utils::world_fns::{NO_CYCLE, PANICKED, SETTLED};
use crate::utils::world_state::WorldState;
use crate::{Decision, Scenario, SEEN_MOST};

/// What a list of answers came to, replayed by [`replay`](crate::replay)
/// on a fresh world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replayed {
    broken: Vec<&'static str>,
    cut: bool,
    steps: u32,
    used: usize,
    next: Option<Decision>,
    panic: Option<String>,
    mismatch: Option<String>,
}

impl Replayed {
    /// What `state`, a state of `scenario`, came to.
    pub(crate) fn new<S: Scenario>(scenario: &S, state: WorldState) -> Self {
        let seen = state.seen;
        let mut broken: Vec<&'static str> = scenario
            .invariants()
            .iter()
            .take(SEEN_MOST)
            .enumerate()
            .filter(|(i, _)| seen.broken_bits() & (1 << i) != 0)
            .map(|(_, name)| *name)
            .collect();
        if seen.is_cycle() {
            broken.push(NO_CYCLE);
        }
        let ended = state.next.is_none() && state.panic.is_none() && state.mismatch.is_none();
        if ended
            && !seen.is_cut()
            && !seen.is_cycle()
            && seen.broken_bits() == 0
            && !seen.is_settled()
        {
            broken.push(SETTLED);
        }
        if state.panic.is_some() {
            broken.push(PANICKED);
        }
        Self {
            broken,
            cut: seen.is_cut(),
            steps: state.steps,
            used: state.used,
            next: state.next,
            panic: state.panic,
            mismatch: state.mismatch,
        }
    }

    /// The names of the properties broken where the list led: invariants,
    /// [`NO_CYCLE`], [`SETTLED`], [`PANICKED`].
    #[must_use]
    pub fn broken(&self) -> &[&'static str] {
        &self.broken
    }

    /// Whether the run was cut off at the bound on depth.
    #[must_use]
    pub const fn is_cut(&self) -> bool {
        self.cut
    }

    /// The steps the run took.
    #[must_use]
    pub const fn steps(&self) -> u32 {
        self.steps
    }

    /// The answers of the list used by the last quiet point.
    #[must_use]
    pub const fn used(&self) -> usize {
        self.used
    }

    /// The decision asked past the end of the list, where the run stopped.
    #[must_use]
    pub const fn next(&self) -> Option<Decision> {
        self.next
    }

    /// What a step panicked with.
    #[must_use]
    pub fn panic(&self) -> Option<&str> {
        self.panic.as_deref()
    }

    /// How the run differs from the one that made the list, if it does.
    #[must_use]
    pub fn mismatch(&self) -> Option<&str> {
        self.mismatch.as_deref()
    }
}
