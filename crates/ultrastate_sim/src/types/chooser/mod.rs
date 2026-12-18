// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer and simulator (the chooser of
// `longshore_common`), Apache-2.0; see NOTICE.

//! Where a world's random decisions come from.

mod chooser_digest;

use crate::{Fault, Kind, Prng, Script};

/// Where a world's random decisions come from.
///
/// Every random decision a world makes goes through its chooser: whether a
/// fault fires ([`Chooser::chance`]) and which of several outcomes happens
/// ([`Chooser::below`]). A [`Chooser::seeded`] chooser draws from a
/// [`Prng`], so a seed gives the same run every time; a
/// [`Chooser::scripted`] one takes its answers from a [`Script`], which
/// lets an explorer try every answer to every decision, and lets a list of
/// answers replay as an ordinary test. A world that hands one chooser to
/// its disk and to its network has one list of answers decide both, in the
/// order of the calls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chooser {
    /// Draws from the sequence of a seed.
    Seeded(Prng),
    /// Takes its answers from a list.
    Scripted(Script),
}

impl Chooser {
    /// Draws from the sequence `seed` gives.
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        Self::Seeded(Prng::new(seed))
    }

    /// Takes its answers from `script`.
    #[must_use]
    pub const fn scripted(script: Script) -> Self {
        Self::Scripted(script)
    }

    /// The script, when the answers come from one.
    #[must_use]
    pub const fn script(&self) -> Option<&Script> {
        match self {
            Self::Seeded(_) => None,
            Self::Scripted(s) => Some(s),
        }
    }

    /// The script, to give it answers, when the answers come from one.
    pub const fn script_mut(&mut self) -> Option<&mut Script> {
        match self {
            Self::Seeded(_) => None,
            Self::Scripted(s) => Some(s),
        }
    }

    /// Whether `fault`, at `per_million` in a million, fires. Nothing is
    /// drawn or asked when the rate is zero.
    pub fn chance(&mut self, fault: Fault, per_million: u32) -> bool {
        match self {
            Self::Seeded(rng) => rng.chance(per_million),
            Self::Scripted(s) => s.chance(fault, per_million),
        }
    }

    /// One of `0..n`, for a draw of `kind`. `n` must not be zero.
    ///
    /// # Panics
    ///
    /// Scripted, for a pick or an act among more than `u16::MAX` outcomes.
    pub fn below(&mut self, kind: Kind, n: u64) -> u64 {
        match self {
            Self::Seeded(rng) => rng.below(n),
            Self::Scripted(s) => s.below(kind, n),
        }
    }

    /// Whether `self` and `other` will answer alike from here on: the same
    /// place in the same seeded sequence, or scripts with the same budgets,
    /// the same kinds taken as usual and the same free faults. A script's
    /// list, its place in it and its seed past the end are left out, as
    /// they only record how a world was reached.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Seeded(a), Self::Seeded(b)) => a == b,
            (Self::Scripted(a), Self::Scripted(b)) => {
                (
                    a.faults_left(),
                    a.orders_left(),
                    a.usual_set(),
                    a.free_set(),
                ) == (
                    b.faults_left(),
                    b.orders_left(),
                    b.usual_set(),
                    b.free_set(),
                )
            }
            (Self::Seeded(_), Self::Scripted(_)) | (Self::Scripted(_), Self::Seeded(_)) => false,
        }
    }
}
