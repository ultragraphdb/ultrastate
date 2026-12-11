// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! What ended a run as a failure.

use crate::utils::world_fns::{NO_CYCLE, PANICKED, SETTLED};
use crate::{Scenario, Seen};

/// What ended a run as a failure, in the order the walk judges them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Broke {
    /// Cut off at the bound on depth.
    Cut,
    /// Came back to a quiet point it passed.
    Cycle,
    /// Broke the invariant of this index: the lowest one broken.
    Invariant(usize),
    /// Ended with something unsettled.
    Unsettled,
    /// A step panicked.
    Panicked,
}

impl Broke {
    /// What breaks at a state whose run saw `seen`, and asks a decision
    /// next when `asks`; `None` when nothing does.
    pub(crate) const fn of(seen: Seen, asks: bool) -> Option<Self> {
        if seen.is_cut() {
            Some(Self::Cut)
        } else if seen.is_cycle() {
            Some(Self::Cycle)
        } else if seen.broken_bits() != 0 {
            Some(Self::Invariant(seen.broken_bits().trailing_zeros() as usize))
        } else if !asks && !seen.is_settled() {
            Some(Self::Unsettled)
        } else {
            None
        }
    }

    /// The name of the property broken; `None` for the bound on depth,
    /// which is no property.
    pub(crate) fn name<S: Scenario>(self, scenario: &S) -> Option<&'static str> {
        match self {
            Self::Cut => None,
            Self::Cycle => Some(NO_CYCLE),
            Self::Unsettled => Some(SETTLED),
            Self::Panicked => Some(PANICKED),
            Self::Invariant(i) => Some(
                scenario
                    .invariants()
                    .get(i)
                    .copied()
                    .unwrap_or("an invariant the scenario does not name"),
            ),
        }
    }
}
