// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the chooser of `longshore_common`),
// Apache-2.0.

//! A list of answers, given in order, and what was asked of them.

mod script_take;

use crate::{Decision, Kind};

/// Answers given in order, and what was asked of them.
///
/// A decision is asked only when it has more than one answer: a fault
/// whose rate is zero, or that the fault budget no longer allows, is
/// answered "no" without being asked, and so is a draw with one outcome. A
/// pick other than the first spends the order budget.
///
/// When the list runs out, the first decision beyond it is kept as
/// [`next`](Script::next), every later decision is answered 0, and the run
/// is [overrun](Script::overrun): what it does from there on is not meant
/// to be used. An explorer's script instead answers 0 past the end of its
/// list and records each decision, so that the explorer can try the other
/// answers later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    answers: Vec<u16>,
    at: usize,
    asked: Vec<Decision>,
    next: Option<Decision>,
    departed: Option<usize>,
    faults: u32,
    orders: Option<u32>,
    usual: u8,
    branching: bool,
}

impl Script {
    /// A script that gives `answers` in order and lets at most `faults`
    /// faults fire.
    #[must_use]
    pub fn new(answers: &[u16], faults: u32) -> Self {
        Self {
            answers: answers.to_vec(),
            at: 0,
            asked: Vec::with_capacity(answers.len()),
            next: None,
            departed: None,
            faults,
            orders: None,
            usual: 0,
            branching: false,
        }
    }

    /// At most `n` picks answered other than the first: every run with up
    /// to `n` departures from the first order of events. Once they are
    /// spent, a pick is answered 0 without being asked.
    #[must_use]
    pub const fn orders(mut self, n: u32) -> Self {
        self.orders = Some(n);
        self
    }

    /// Answer every draw of `kind` with its usual outcome without asking
    /// it: the first of a pick or an act, the middle of a size, the common
    /// side of odds.
    #[must_use]
    pub const fn usual(mut self, kind: Kind) -> Self {
        self.usual |= kind.bit();
        self
    }

    /// The same, answering 0 past the end of its list and recording each
    /// decision there, as an explorer's script does.
    pub(crate) const fn branching(mut self) -> Self {
        self.branching = true;
        self
    }

    /// The same, with the kinds in `usual` (one bit each) taken as usual.
    pub(crate) const fn usual_bits(mut self, usual: u8) -> Self {
        self.usual = usual;
        self
    }

    /// Give `answers` next, before any answer past the end of the list.
    /// Answers listed and not yet used are dropped first.
    pub(crate) fn queue(&mut self, answers: &[u16]) {
        self.answers.truncate(self.at);
        self.answers.extend_from_slice(answers);
    }

    /// Every decision asked so far, in order, up to the end of the list.
    #[must_use]
    pub fn asked(&self) -> &[Decision] {
        &self.asked
    }

    /// The answers given so far, one for each decision in
    /// [`asked`](Self::asked).
    #[must_use]
    pub fn given(&self) -> &[u16] {
        &self.answers[..self.at]
    }

    /// How many answers of the list have been used.
    #[must_use]
    pub const fn used(&self) -> usize {
        self.at
    }

    /// The first decision asked after the list ran out.
    #[must_use]
    pub const fn next(&self) -> Option<Decision> {
        self.next
    }

    /// Whether a decision was asked after the list ran out.
    #[must_use]
    pub const fn overrun(&self) -> bool {
        self.next.is_some()
    }

    /// The place in the list of the first answer out of range for the
    /// decision it was given to, which was answered 0 instead: the run
    /// differs from the one that made the list.
    #[must_use]
    pub const fn departed(&self) -> Option<usize> {
        self.departed
    }

    /// How many more faults may fire.
    #[must_use]
    pub const fn faults_left(&self) -> u32 {
        self.faults
    }

    /// How many more departures from the first order are allowed; `None`
    /// when unbounded.
    #[must_use]
    pub const fn orders_left(&self) -> Option<u32> {
        self.orders
    }

    /// The kinds taken as usual, one bit each.
    pub(crate) const fn usual_set(&self) -> u8 {
        self.usual
    }
}
