// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A leaf state and a signal that no state handled.

/// A signal that arrived in a leaf state and that no state handled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct Unhandled {
    /// The leaf state the machine was in.
    pub(crate) leaf: &'static str,
    /// The signal's name.
    pub(crate) signal: &'static str,
    /// The leaf's number among the states, and the signal's index: the
    /// order the pairs stand in.
    pub(crate) at: (usize, usize),
    /// How often it happened.
    pub(crate) count: u64,
}

impl Unhandled {
    /// The leaf state's name.
    #[must_use]
    pub const fn leaf(&self) -> &'static str {
        self.leaf
    }

    /// The signal's name.
    #[must_use]
    pub const fn signal(&self) -> &'static str {
        self.signal
    }

    /// The leaf state's number and the signal's index.
    #[must_use]
    pub const fn at(&self) -> (usize, usize) {
        self.at
    }

    /// How many times the pair was seen.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// The signal `signal` arrived `count` times in `leaf`, unhandled;
    /// `at` is the leaf's number and the signal's index.
    #[must_use]
    pub const fn new(
        leaf: &'static str,
        signal: &'static str,
        at: (usize, usize),
        count: u64,
    ) -> Self {
        Unhandled {
            leaf,
            signal,
            at,
            count,
        }
    }
}
