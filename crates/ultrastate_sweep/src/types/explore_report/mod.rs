// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `Report`),
// Apache-2.0.

//! What an exploration of a world covered, counted.

mod explore_report_display;

use crate::utils::tally::Tally;
use crate::{Bounds, Kept};
use std::time::Duration;

/// The counts of an exploration of a world.
///
/// A *state* is a decision with the answers given since the last quiet
/// point, or the end of a run; each answer a state's decision offers when
/// the state is expanded is an *event*. A state is expanded when first
/// visited, and again when reached with more steps left before the bound
/// on depth. Every event is tried, so an exploration that covered its
/// space has `tried == events`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExploreReport {
    tally: Tally,
    elapsed: Duration,
    bounds: Bounds,
    kept: Kept,
}

impl ExploreReport {
    /// The report of `tally`, after `elapsed`, within `bounds`.
    pub(crate) const fn new(tally: Tally, elapsed: Duration, bounds: Bounds, kept: Kept) -> Self {
        Self {
            tally,
            elapsed,
            bounds,
            kept,
        }
    }

    /// The distinct states visited.
    #[must_use]
    pub const fn states(&self) -> usize {
        self.tally.states
    }

    /// The answers offered by the decisions of the states expanded.
    #[must_use]
    pub const fn events(&self) -> usize {
        self.tally.events
    }

    /// The answers tried.
    #[must_use]
    pub const fn tried(&self) -> usize {
        self.tally.tried
    }

    /// The steps of the world the walk took.
    #[must_use]
    pub const fn steps(&self) -> usize {
        self.tally.steps
    }

    /// The steps run again to bring back a quiet point that had no copy.
    #[must_use]
    pub const fn rerun(&self) -> usize {
        self.tally.rerun
    }

    /// The copies of the world taken.
    #[must_use]
    pub const fn copies(&self) -> usize {
        self.tally.copies
    }

    /// The first merges audited. Worlds compared by behaviour are audited
    /// only where the walk goes on from a quiet point some state was
    /// visited from.
    #[must_use]
    pub const fn audits(&self) -> usize {
        self.tally.audits
    }

    /// The audits that passed against the walk's record of what each
    /// answer led to, with no world built again.
    #[must_use]
    pub const fn recorded(&self) -> usize {
        self.tally.recorded
    }

    /// The longest list of answers that led to a state.
    #[must_use]
    pub const fn answers(&self) -> usize {
        self.tally.answers
    }

    /// The most steps a run took to a state.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.tally.depth
    }

    /// The time the exploration took.
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// The bounds it ran within.
    #[must_use]
    pub const fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// Where the world was kept.
    #[must_use]
    pub const fn kept(&self) -> Kept {
        self.kept
    }
}
