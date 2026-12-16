// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The pairs of node and event one arm admits: those of its joint check, or of its
/// representatives when the obligations abstract its calls, and those of the check of its read
/// set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmPairs {
    tag: String,
    exact: u64,
    refilled: u64,
    represented: u64,
    abstracted: u128,
    sampled: u64,
}

impl ArmPairs {
    /// The pairs of the arm `tag`: `exact` of its joint check, `represented` of its
    /// representatives, standing for the `abstracted` pairs of its abstracted check, and
    /// `sampled` of the check of its read set.
    #[must_use]
    pub fn new(tag: &str, exact: u64, represented: u64, abstracted: u128, sampled: u64) -> Self {
        Self {
            tag: tag.to_owned(),
            exact,
            refilled: 0,
            represented,
            abstracted,
            sampled,
        }
    }

    /// These pairs with `refilled` of the joint check's pairs taken again, the fields the arm
    /// does not read at other values.
    #[must_use]
    pub fn with_refilled(self, refilled: u64) -> Self {
        Self { refilled, ..self }
    }

    /// The arm's tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The pairs of the joint check; 0 when the obligations abstract the arm's calls.
    #[must_use]
    pub fn exact(&self) -> u64 {
        self.exact
    }

    /// The joint check's pairs taken again with the fields the arm does not read at other values;
    /// 0 when no such field has two values, or the obligations abstract the arm's calls.
    #[must_use]
    pub fn refilled(&self) -> u64 {
        self.refilled
    }

    /// The pairs of the representatives; 0 unless the obligations abstract the arm's calls.
    #[must_use]
    pub fn represented(&self) -> u64 {
        self.represented
    }

    /// The pairs the abstracted check evaluates, each a tuple of the calls' values from their
    /// result sets with the other fields read and an event; 0 unless the obligations abstract
    /// the arm's calls.
    #[must_use]
    pub fn abstracted(&self) -> u128 {
        self.abstracted
    }

    /// The pairs of the check of the read set: two for each random node.
    #[must_use]
    pub fn sampled(&self) -> u64 {
        self.sampled
    }

    /// Every pair the arm admits: exact, refilled, represented and sampled.
    #[must_use]
    pub fn admitted(&self) -> u64 {
        self.exact
            .saturating_add(self.refilled)
            .saturating_add(self.represented)
            .saturating_add(self.sampled)
    }
}
