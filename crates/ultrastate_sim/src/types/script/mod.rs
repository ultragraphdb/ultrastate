// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer and simulator (the chooser of
// `longshore_common`), Apache-2.0; see NOTICE.

//! A list of answers, given in order, and what was asked of them.

mod script_part_eq;
mod script_take;

use crate::{Decision, Fault, Kind, Prng};

/// What answers a decision asked past the end of the list, told the
/// decision and the script as it stands.
pub type Branch = fn(Decision, &Script) -> u16;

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
/// to be used. A script made [`branching`](Script::branching) instead lets
/// a function answer past the end and records each decision; one made to
/// go [`beyond`](Script::beyond) draws its answers from a seed and records
/// nothing.
#[derive(Clone, Debug)]
pub struct Script {
    answers: Vec<u16>,
    at: usize,
    asked: Vec<Decision>,
    next: Option<Decision>,
    departed: Option<usize>,
    faults: u32,
    free: Vec<Fault>,
    orders: Option<u32>,
    usual: u8,
    branch: Option<Branch>,
    beyond: Option<Prng>,
    past: u64,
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
            free: Vec::new(),
            orders: None,
            usual: 0,
            branch: None,
            beyond: None,
            past: 0,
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
    /// it: the first of a pick or an act, the middle of a size or a wait,
    /// the common side of odds.
    #[must_use]
    pub const fn usual(mut self, kind: Kind) -> Self {
        self.usual |= kind.bit();
        self
    }

    /// The same, with the kinds in `usual` (one bit each, as
    /// [`Kind::bit`] gives them) taken as usual.
    #[must_use]
    pub const fn usual_bits(mut self, usual: u8) -> Self {
        self.usual = usual;
        self
    }

    /// Let `fault` fire without spending the fault budget. Every fault
    /// spends it to start with: a script that may hold back an event
    /// without limit can hold the same one back for ever.
    #[must_use]
    pub fn free(mut self, fault: Fault) -> Self {
        if let Err(at) = self.free.binary_search_by(|f| f.name().cmp(fault.name())) {
            self.free.insert(at, fault);
        }
        self
    }

    /// Past the end of the list, answer each decision with what `branch`
    /// returns, told the decision and the script, and record both, as an
    /// explorer does that tries every answer in a copy of the world. The
    /// run is not overrun.
    #[must_use]
    pub const fn branching(mut self, branch: Branch) -> Self {
        self.branch = Some(branch);
        self
    }

    /// Past the end of the list, answer from the sequence `seed` gives,
    /// each answer uniform among the decision's answers. Nothing past the
    /// end is recorded and the run is not overrun. A script that is also
    /// [`branching`](Self::branching) lets its function answer instead.
    #[must_use]
    pub fn beyond(mut self, seed: u64) -> Self {
        self.beyond = Some(Prng::new(seed));
        self
    }

    /// Give `answers` next, before any answer past the end of the list.
    /// Answers listed and not yet used are dropped first.
    pub fn queue(&mut self, answers: &[u16]) {
        self.answers.truncate(self.at);
        self.answers.extend_from_slice(answers);
    }

    /// Make room to record `decisions` more decisions past the list without
    /// allocating: for a world on the heap whose steps run where allocating
    /// is refused.
    pub fn reserve(&mut self, decisions: usize) {
        self.answers.reserve(decisions);
        self.asked.reserve(decisions);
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
    #[must_use]
    pub const fn usual_set(&self) -> u8 {
        self.usual
    }

    /// The faults that fire without spending the budget, ordered by name.
    #[must_use]
    pub fn free_set(&self) -> &[Fault] {
        &self.free
    }

    /// How many decisions were answered from the seed of
    /// [`beyond`](Self::beyond).
    #[must_use]
    pub const fn past(&self) -> u64 {
        self.past
    }
}
