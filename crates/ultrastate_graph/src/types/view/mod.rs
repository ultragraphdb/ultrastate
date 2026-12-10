// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a drawing shows.

mod view_default;

use crate::{Counts, Row};

/// What of a machine a drawing shows.
#[derive(Clone, Copy, Debug)]
pub struct View<'a> {
    pub(crate) folded: &'a [&'a str],
    pub(crate) level: Option<u8>,
    pub(crate) briefs: bool,
    pub(crate) counts: Option<&'a Counts>,
}

impl<'a> View<'a> {
    /// Everything: no state folded, the briefs of actions shown, no
    /// counts.
    #[must_use]
    pub const fn new() -> Self {
        View {
            folded: &[],
            level: None,
            briefs: true,
            counts: None,
        }
    }

    /// With the states named in `states` folded: their rows not shown.
    #[must_use]
    pub const fn fold(mut self, states: &'a [&'a str]) -> Self {
        self.folded = states;
        self
    }

    /// With every state at `level` or deeper folded, the top states
    /// being at level 1: `level(2)` shows the top states' own rows and
    /// their substates folded.
    #[must_use]
    pub const fn level(mut self, level: u8) -> Self {
        self.level = Some(level);
        self
    }

    /// With the briefs of actions shown, or not.
    #[must_use]
    pub const fn briefs(mut self, shown: bool) -> Self {
        self.briefs = shown;
        self
    }

    /// With the count of each row that has a counter, and the unhandled
    /// pairs that were met.
    #[must_use]
    pub const fn counts(mut self, counts: &'a Counts) -> Self {
        self.counts = Some(counts);
        self
    }

    /// Whether the state of `row` is folded.
    pub(crate) fn folds(&self, row: &Row) -> bool {
        self.folded.contains(&row.name) || self.level.is_some_and(|l| row.level + 1 >= l)
    }
}
