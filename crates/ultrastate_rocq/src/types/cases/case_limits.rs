// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// How many cases a comparison has, and the seed that chooses them where they are not all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaseLimits {
    pairs: usize,
    states: usize,
    seed: u64,
}

impl CaseLimits {
    /// At most `pairs` pairs of a node and an event, and at most `states` states, at each
    /// configuration, chosen by `seed`.
    #[must_use]
    pub const fn new(pairs: usize, states: usize, seed: u64) -> Self {
        Self {
            pairs,
            states,
            seed,
        }
    }

    /// The most pairs of a node and an event on which a configuration compares `Step`.
    #[must_use]
    pub const fn pairs(&self) -> usize {
        self.pairs
    }

    /// The most states in which a configuration compares `Next` and the properties.
    #[must_use]
    pub const fn states(&self) -> usize {
        self.states
    }

    /// The seed of the choice.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }
}

impl Default for CaseLimits {
    /// 40,000 pairs and 2,000 states.
    fn default() -> Self {
        Self::new(40_000, 2_000, 0x0075_6C74_7261)
    }
}
