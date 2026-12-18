// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Every state of a machine, layer by layer.

use super::machine::{Doing, Found, Layer, MachineScenario, Root};
use super::{threads, Arrivals, ClusterRun, SimNodeIo, Strike};
use longshore_explore::{check, Bounds, Failure};
use std::collections::HashSet;
use std::fmt::{self, Write};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ultrastate_sim::DiskConfig;

/// An exploration that has found no broken rule.
#[derive(Debug, Default)]
pub struct Exploration {
    pub roots: HashSet<Root>,
    pub strikes: HashSet<(Doing, Strike)>,
    pub layers: usize,
    pub states: usize,
    pub generated: usize,
    pub elapsed: Duration,
}

/// What an exploration allows.
#[derive(Clone, Copy, Debug)]
pub struct Allowed {
    /// The most events between two roots.
    pub events: u32,
    /// The most ends of the process in a row.
    pub exits: u32,
    /// The longest it may take.
    pub time: Duration,
    /// The machine's disk.
    pub disk: DiskConfig,
}

impl Allowed {
    /// `events` and `exits`, within `time`, on the disk of every node.
    pub const fn new(events: u32, exits: u32, time: Duration) -> Self {
        Self {
            events,
            exits,
            time,
            disk: SimNodeIo::DISK,
        }
    }
}

impl Exploration {
    /// Every state of node `me` that can be reached from `first`.
    ///
    /// # Errors
    /// What broke a rule and how, or the limit that was reached.
    pub fn of(me: i32, first: Root, allowed: Allowed) -> Result<Self, String> {
        let mut all = Self::default();
        let mut next = vec![first];
        let start = Instant::now();
        while !next.is_empty() {
            all.layers += 1;
            all.roots.extend(next.iter().cloned());
            let left = allowed.time.saturating_sub(start.elapsed());
            let found = all.layer(
                me,
                &next,
                Allowed {
                    time: left,
                    ..allowed
                },
            )?;
            all.strikes.extend(found.strikes);
            next = found.roots.into_iter().collect();
            next.retain(|root| !all.roots.contains(root));
            all.elapsed = start.elapsed();
        }
        Ok(all)
    }

    /// The roots reached from `roots`, each by every run to the next.
    ///
    /// # Errors
    /// As for [`Exploration::of`].
    pub fn layer(&mut self, me: i32, roots: &[Root], allowed: Allowed) -> Result<Found, String> {
        let cluster = ClusterRun::shared();
        let layer = Arc::new(Layer {
            me,
            arrivals: Arrivals::in_cluster(me, cluster),
            cluster,
            events: allowed.events,
            exits: allowed.exits,
            disk: allowed.disk,
            found: Mutex::default(),
        });
        let bounds = Bounds::new()
            .faults(0)
            .timeout(allowed.time)
            .states(usize::MAX)
            .threads(threads());
        let scenario = MachineScenario {
            layer: Arc::clone(&layer),
            roots: roots.into(),
            bounds,
        };
        let report = check(&scenario).map_err(|failure| told(&scenario, &failure))?;
        self.states += report.states;
        self.generated += report.generated;
        let found = std::mem::take(&mut *layer.found.lock().unwrap());
        Ok(found)
    }
}

impl fmt::Display for Exploration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let resting = self.roots.iter().filter(|root| root.is_resting()).count();
        let (roots, off) = (self.roots.len(), self.roots.len() - resting);
        write!(
            f,
            "{} states ({} generated) from {roots} roots, {resting} resting and {off} off, in {} \
             layers and {:.1?}",
            self.states, self.generated, self.layers, self.elapsed
        )
    }
}

/// The failure, and for a broken rule the moves that break it.
fn told(scenario: &MachineScenario, failure: &Failure) -> String {
    let mut text = failure.to_string();
    if let Failure::Broken { answers, .. } = failure {
        for line in scenario.story(answers) {
            write!(text, "\n  {line}").unwrap();
        }
    }
    text
}
