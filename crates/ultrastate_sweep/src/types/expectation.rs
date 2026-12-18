// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the checker looks for in a property.

/// Whether a property is to hold always, eventually or sometimes; the terms are stateright's
/// (<https://github.com/stateright/stateright>).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Expectation {
    /// In every reachable state.
    Always,
    /// On every behaviour, in some state of it.
    Eventually,
    /// In some reachable state.
    Sometimes,
}

impl Expectation {
    /// Whether a discovery breaks the property: for `Always` and `Eventually` it is a
    /// counterexample, for `Sometimes` an example.
    #[must_use]
    pub const fn discovery_is_failure(self) -> bool {
        !matches!(self, Expectation::Sometimes)
    }
}
