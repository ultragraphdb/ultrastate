// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Whether a discovery is an example or a counterexample.

use crate::Expectation;
use std::fmt;

/// Whether a discovery is an example (of a `sometimes` property) or a
/// counterexample (of an `always` or `eventually` property).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryClassification {
    /// An example of a `sometimes` property.
    Example,
    /// A counterexample to an `always` or `eventually` property.
    Counterexample,
}

impl From<Expectation> for DiscoveryClassification {
    fn from(expectation: Expectation) -> Self {
        if expectation.discovery_is_failure() {
            DiscoveryClassification::Counterexample
        } else {
            DiscoveryClassification::Example
        }
    }
}

impl fmt::Display for DiscoveryClassification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiscoveryClassification::Example => f.write_str("example"),
            DiscoveryClassification::Counterexample => f.write_str("counterexample"),
        }
    }
}
