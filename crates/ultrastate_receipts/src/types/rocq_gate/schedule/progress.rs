// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use crate::types::rocq_gate::outcome::Outcome;

/// How far the gate is with a unit.
#[derive(Clone, Debug, Default)]
pub(super) enum State {
    /// It waits for the units it requires.
    #[default]
    Waiting,
    /// A job compiles or probes it.
    Running,
    /// Others can require it.
    Compiled,
    /// No file of it was accepted.
    Failed,
}

/// A unit's progress.
#[derive(Clone, Debug, Default)]
pub(super) struct Progress {
    pub(super) state: State,
    /// The number of the candidate that is tried or was accepted.
    pub(super) at: usize,
    /// The key under which the candidate is compiled.
    pub(super) key: String,
    /// Whether a probe decides it, beyond that it compiles.
    pub(super) is_probed: bool,
    /// Whether its probe was accepted.
    pub(super) is_accepted: bool,
    /// How long compiling its candidates took, and the most memory it took.
    pub(super) time: Duration,
    pub(super) peak_mb: u64,
    /// The outcome of the candidates that were not accepted that says the most.
    pub(super) failure: Option<Outcome>,
}

impl Progress {
    /// Takes over the outcome of a candidate that was not accepted.
    pub(super) fn fail(&mut self, outcome: Outcome) {
        let is_better = |known: &Outcome| outcome.outweighs(known);
        if self.failure.as_ref().is_none_or(is_better) {
            self.failure = Some(outcome);
        }
    }
}
