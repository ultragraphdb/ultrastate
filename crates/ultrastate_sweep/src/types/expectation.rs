// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Whether a property is to hold always, eventually or sometimes.

/// Whether a property is to hold always, eventually or sometimes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Expectation {
    /// The property holds in every reachable state.
    Always,
    /// Every path reaches a state in which the property holds.
    Eventually,
    /// The property holds in at least one reachable state.
    Sometimes,
}

impl Expectation {
    /// Whether a discovery for a property of this expectation is a
    /// counterexample: true for `Always` and `Eventually`.
    #[must_use]
    pub const fn discovery_is_failure(self) -> bool {
        match self {
            Expectation::Always | Expectation::Eventually => true,
            Expectation::Sometimes => false,
        }
    }
}
