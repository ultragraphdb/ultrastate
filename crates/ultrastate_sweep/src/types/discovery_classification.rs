// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a discovery shows of its property.

use crate::Expectation;
use std::fmt;

/// An example, the discovery of a `sometimes` property, or a counterexample, that of an
/// `always` or `eventually` property.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DiscoveryClassification {
    /// The property holds in a reachable state, as hoped.
    Example,
    /// The property is broken.
    Counterexample,
}

impl From<Expectation> for DiscoveryClassification {
    fn from(expectation: Expectation) -> Self {
        if expectation.discovery_is_failure() {
            Self::Counterexample
        } else {
            Self::Example
        }
    }
}

impl fmt::Display for DiscoveryClassification {
    /// `example` or `counterexample`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Example => "example",
            Self::Counterexample => "counterexample",
        })
    }
}
