// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use crate::types::crate_receipt::Key;
use crate::RocqClaim;

/// A claim that Rocq is about to check, with the value of everything it rests on from before the
/// run, so that a file changed meanwhile is not recorded as the one that was proved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RocqPending {
    claim: RocqClaim,
    values: BTreeMap<Key, String>,
}

impl RocqPending {
    /// The claim with the values of what it rests on.
    pub(crate) const fn new(claim: RocqClaim, values: BTreeMap<Key, String>) -> Self {
        Self { claim, values }
    }

    /// The claim.
    #[must_use]
    pub const fn claim(&self) -> &RocqClaim {
        &self.claim
    }

    /// The value of each thing the claim rests on, those that count for every claim among them.
    #[must_use]
    pub const fn values(&self) -> &BTreeMap<Key, String> {
        &self.values
    }

    /// The claim and the values, apart.
    pub(crate) fn into_parts(self) -> (RocqClaim, BTreeMap<Key, String>) {
        (self.claim, self.values)
    }
}
