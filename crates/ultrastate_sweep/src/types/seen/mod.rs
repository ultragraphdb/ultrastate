// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! What a scenario sees at a quiet point.

/// The most invariants, and the most cases, one scenario names.
pub const SEEN_MOST: usize = 16;

/// What a scenario sees at a quiet point, between two steps: which of its
/// invariants are broken, which of its cases were reached, and whether
/// everything it started has finished. The explorer adds whether a run was
/// cut off at its bound on depth, or came back to a quiet point it had
/// passed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Seen {
    broken: u16,
    reached: u16,
    settled: bool,
    cut: bool,
    cycle: bool,
}

impl Seen {
    /// Nothing broken, nothing reached, not settled.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            broken: 0,
            reached: 0,
            settled: false,
            cut: false,
            cycle: false,
        }
    }

    /// Invariant `i` (an index into [`Scenario::invariants`](crate::Scenario::invariants))
    /// is broken.
    ///
    /// # Panics
    ///
    /// When `i` is [`SEEN_MOST`] or more.
    #[must_use]
    pub fn broken(mut self, i: usize) -> Self {
        assert!(i < SEEN_MOST, "invariant {i}: at most {SEEN_MOST}");
        self.broken |= 1 << i;
        self
    }

    /// Case `i` (an index into [`Scenario::cases`](crate::Scenario::cases))
    /// was reached.
    ///
    /// # Panics
    ///
    /// When `i` is [`SEEN_MOST`] or more.
    #[must_use]
    pub fn reached(mut self, i: usize) -> Self {
        assert!(i < SEEN_MOST, "case {i}: at most {SEEN_MOST}");
        self.reached |= 1 << i;
        self
    }

    /// Whether everything the scenario started has finished: nothing
    /// pending, every request answered.
    #[must_use]
    pub const fn settled(mut self, settled: bool) -> Self {
        self.settled = settled;
        self
    }

    /// The broken invariants, one bit each.
    #[must_use]
    pub const fn broken_bits(self) -> u16 {
        self.broken
    }

    /// The cases reached, one bit each.
    #[must_use]
    pub const fn reached_bits(self) -> u16 {
        self.reached
    }

    /// Whether everything had finished.
    #[must_use]
    pub const fn is_settled(self) -> bool {
        self.settled
    }

    /// Whether the run was cut off at its bound on depth.
    #[must_use]
    pub const fn is_cut(self) -> bool {
        self.cut
    }

    /// Whether a step that went on left the world at the digest of a
    /// quiet point the run had passed ([`NO_CYCLE`](crate::NO_CYCLE)).
    #[must_use]
    pub const fn is_cycle(self) -> bool {
        self.cycle
    }

    /// The same, cut off at the bound on depth.
    pub(crate) const fn cut_off(mut self) -> Self {
        self.cut = true;
        self
    }

    /// The same, come back to a quiet point passed.
    pub(crate) const fn cycled(mut self) -> Self {
        self.cycle = true;
        self
    }

    /// `later`, what the scenario shows at the next quiet point, seen after
    /// `self` with no answer between them: what either broke or reached, and
    /// whether `later` has settled. Whether the run was cut off or came back
    /// to a quiet point stays `self`'s: only the explorer marks those.
    pub(crate) const fn then(self, later: Self) -> Self {
        Self {
            broken: self.broken | later.broken,
            reached: self.reached | later.reached,
            settled: later.settled,
            cut: self.cut,
            cycle: self.cycle,
        }
    }
}
