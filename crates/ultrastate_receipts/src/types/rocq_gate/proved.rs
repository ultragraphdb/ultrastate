// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use super::{ClaimName, Outcome};

/// What a run of the gate found of one proof.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proved {
    outcomes: BTreeMap<ClaimName, Outcome>,
    is_recorded: bool,
}

impl Proved {
    /// The `outcomes` of a run, after which the record holds the proof of the specification or
    /// not.
    pub(super) const fn new(outcomes: BTreeMap<ClaimName, Outcome>, is_recorded: bool) -> Self {
        Self {
            outcomes,
            is_recorded,
        }
    }

    /// How each claim ended that was asked for or that one of these requires.
    #[must_use]
    pub const fn outcomes(&self) -> &BTreeMap<ClaimName, Outcome> {
        &self.outcomes
    }

    /// Whether the specification is proved: the record holds the theorem and, for a translated
    /// specification, the comparison, and no claim of the run failed.
    #[must_use]
    pub fn is_proved(&self) -> bool {
        self.is_recorded && self.outcomes.values().all(Outcome::holds)
    }
}
