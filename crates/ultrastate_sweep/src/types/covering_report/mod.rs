// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a covering search found.

mod covering_report_display;

use crate::{Path, Receipt};

/// The result of a [`CoveringSearch`](crate::CoveringSearch) that ran to its end.
///
/// Its counts are not those of the reachable states: a full run of the model may reach many more.
#[derive(Clone, Debug)]
pub struct CoveringReport<State, Action> {
    kept: Vec<State>,
    receipt: Receipt,
    expanded: usize,
    covered: Vec<&'static str>,
    not_covered: Vec<&'static str>,
    violations: Vec<(&'static str, Path<State, Action>)>,
}

impl<State, Action> CoveringReport<State, Action> {
    /// The report of a search that kept `kept`, counted `receipt`, expanded `expanded` states and
    /// found `violations`; `covered` and `not_covered` are the properties no kept state violated.
    pub(crate) fn new(
        kept: Vec<State>,
        receipt: Receipt,
        expanded: usize,
        (covered, not_covered): (Vec<&'static str>, Vec<&'static str>),
        violations: Vec<(&'static str, Path<State, Action>)>,
    ) -> Self {
        Self {
            kept,
            receipt,
            expanded,
            covered,
            not_covered,
            violations,
        }
    }

    /// The states kept at the end, none of which covers another. Under the conditions of
    /// [`Covering`](crate::Covering), each reachable state is covered by one of them.
    #[must_use]
    pub fn kept(&self) -> &[State] {
        &self.kept
    }

    /// The states visited: those no kept state covered when they were reached.
    #[must_use]
    pub const fn visited(&self) -> usize {
        self.receipt.states()
    }

    /// The states expanded. A state covered by a later one before its turn is not.
    #[must_use]
    pub const fn expanded(&self) -> usize {
        self.expanded
    }

    /// The counts of the search: its states are those visited, its events the actions the
    /// expanded states offered, its steps those that led to a state within the boundary, covered
    /// or not, and its depth the length of the longest path it followed.
    #[must_use]
    pub const fn receipt(&self) -> Receipt {
        self.receipt
    }

    /// The preserved properties that no kept state violates. They hold in every reachable state
    /// under the conditions of [`Covering`](crate::Covering).
    #[must_use]
    pub fn covered(&self) -> &[&'static str] {
        &self.covered
    }

    /// The properties that no kept state violates but that are not preserved. A reachable state
    /// left out may violate them.
    #[must_use]
    pub fn not_covered(&self) -> &[&'static str] {
        &self.not_covered
    }

    /// Each property violated in a visited state, with a path from an initial state to the first
    /// such state. The path need not be a shortest one.
    #[must_use]
    pub fn violations(&self) -> &[(&'static str, Path<State, Action>)] {
        &self.violations
    }
}
