// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A run reported while it runs and when it ends.

use crate::{Checker, DiscoveryClassification, Model, ReportDiscovery, Reporter};
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// The longest a reporter waits before it looks whether the run ended.
const POLL: Duration = Duration::from_millis(10);

impl<M> Checker<M>
where
    M: Model,
    M::State: Hash + Clone + PartialEq,
    M::Action: Clone + Debug + PartialEq,
{
    /// Reports the counts to `reporter` every [`Reporter::delay`] until the
    /// run ends, then joins it and reports the final counts, the outcome and
    /// the discoveries.
    #[must_use]
    pub fn report<R: Reporter<M>>(self, reporter: &mut R) -> Self {
        while !self.is_done() {
            reporter.report_checking(&self.receipt(), false);
            let until = Instant::now() + reporter.delay();
            while !self.is_done() && Instant::now() < until {
                std::thread::sleep(POLL.min(until.saturating_duration_since(Instant::now())));
            }
        }
        let checker = self.join();
        reporter.report_checking(&checker.receipt(), true);
        reporter.report_outcome(&checker.outcome());
        let discoveries = checker
            .discoveries()
            .into_iter()
            .map(|(name, path)| {
                let classification = checker
                    .discovery_classification(name)
                    .unwrap_or(DiscoveryClassification::Counterexample);
                (name, ReportDiscovery::new(path, classification))
            })
            .collect::<BTreeMap<_, _>>();
        reporter.report_discoveries(checker.model(), discoveries);
        checker
    }
}
