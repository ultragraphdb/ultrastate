// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The value a domain declares for "none", beside the domain: `NoBallot == -1` in
/// `OptBallot == Ballot \cup {NoBallot}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentinel {
    name: String,
    value: i64,
}

impl Sentinel {
    /// The sentinel defined as `name` with value `value`.
    #[must_use]
    pub fn new(name: &str, value: i64) -> Self {
        Self {
            name: name.to_owned(),
            value,
        }
    }

    /// The definition's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its value.
    #[must_use]
    pub fn value(&self) -> i64 {
        self.value
    }
}
