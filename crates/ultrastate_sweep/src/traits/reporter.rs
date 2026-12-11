// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A reporter of a run's progress and discoveries.

use crate::{Model, Receipt, ReportDiscovery, SweepError};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::time::Duration;

/// Receives a run's counts while it runs, and its outcome and discoveries
/// at the end ([`Checker::report`](crate::Checker::report)).
pub trait Reporter<M: Model> {
    /// Receives the counts so far; `done` once the run has ended.
    fn report_checking(&mut self, receipt: &Receipt, done: bool);

    /// Receives the outcome ([`Checker::outcome`](crate::Checker::outcome))
    /// once the run has ended. Does nothing by default.
    fn report_outcome(&mut self, _outcome: &Result<Receipt, SweepError>) {}

    /// Receives the discoveries, by property name, once the run has ended.
    fn report_discoveries(
        &mut self,
        model: &M,
        discoveries: BTreeMap<&'static str, ReportDiscovery<M>>,
    ) where
        M::Action: Debug + PartialEq,
        M::State: PartialEq;

    /// The time between two reports of the counts.
    fn delay(&self) -> Duration {
        Duration::from_millis(1_000)
    }
}
