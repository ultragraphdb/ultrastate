// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! How far an exploration of a world looks.

mod bounds_display;

use crate::utils::seeded::past_the_list;
use crate::{Kind, Script};
use std::time::Duration;

/// How far an exploration of a [`Scenario`](crate::Scenario)'s world looks.
///
/// The faults, the departures from the first order of events and the kinds
/// taken as usual bound the space: every run within them is explored. The
/// depth, the states and the time bound the run: an exploration that
/// reaches one fails naming it
/// ([`ExploreError::Bounded`](crate::ExploreError::Bounded)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Bounds {
    faults: u32,
    orders: Option<u32>,
    depth: u32,
    states: usize,
    timeout: Duration,
    repeats: bool,
    usual: u8,
    audit_runs: u32,
    audit_steps: u32,
}

impl Default for Bounds {
    fn default() -> Self {
        Self::new()
    }
}

impl Bounds {
    /// Two faults, any departures from the first order, a depth of a
    /// thousand steps, ten million states, a minute; a run may not come
    /// back to a quiet point it passed; no kind taken as usual; a merge
    /// audited by behaviour in four runs of 32 quiet points.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            faults: 2,
            orders: None,
            depth: 1_000,
            states: 10_000_000,
            timeout: Duration::from_secs(60),
            repeats: false,
            usual: 0,
            audit_runs: 4,
            audit_steps: 32,
        }
    }

    /// At most `faults` faults fire in a run.
    #[must_use]
    pub const fn faults(mut self, faults: u32) -> Self {
        self.faults = faults;
        self
    }

    /// At most `orders` departures from the first order of events in a
    /// run: picks answered other than the first.
    #[must_use]
    pub const fn orders(mut self, orders: u32) -> Self {
        self.orders = Some(orders);
        self
    }

    /// A run that has taken `depth` steps without ending is cut off there,
    /// and the exploration fails naming the bound.
    #[must_use]
    pub const fn depth(mut self, depth: u32) -> Self {
        self.depth = depth;
        self
    }

    /// An exploration that finds more than `states` distinct states fails.
    #[must_use]
    pub const fn states(mut self, states: usize) -> Self {
        self.states = states;
        self
    }

    /// An exploration not finished after `timeout` fails.
    #[must_use]
    pub const fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// A step that returns [`Stepped::Going`](crate::Stepped::Going) may
    /// leave the world at the digest of a quiet point the run passed:
    /// [`NO_CYCLE`](crate::NO_CYCLE) is not checked, and the state is
    /// merged by key as any other. For a world whose driver chooses each
    /// event, where an event that changes nothing is no livelock. The bound
    /// on depth still ends a run that never ends.
    #[must_use]
    pub const fn repeats_allowed(mut self) -> Self {
        self.repeats = true;
        self
    }

    /// Draws of `kind` take their usual outcome without being asked.
    #[must_use]
    pub const fn usual(mut self, kind: Kind) -> Self {
        self.usual |= kind.bit();
        self
    }

    /// Audit a first merge of worlds that cannot be compared whole
    /// ([`Scenario::same`](crate::Scenario::same) is `None`) by following
    /// both lists on in `runs` runs, each for `steps` quiet points past the
    /// merge: the first answering 0 to every decision, each other answering
    /// from a seed of its own. The two must reach the same digests and see
    /// the same.
    ///
    /// Such a merge is audited where the walk goes on from it and a state
    /// was visited from its quiet point: elsewhere nothing merges, or
    /// nothing follows. The list that merged is first followed on from a
    /// copy of the walk's world, and passes when each state it reaches is
    /// the one the walk recorded for the same answer; only where the record
    /// does not settle it are both lists followed on fresh worlds.
    #[must_use]
    pub const fn audit(mut self, runs: u32, steps: u32) -> Self {
        self.audit_runs = runs;
        self.audit_steps = steps;
        self
    }

    /// The runs that audit a merge by behaviour.
    #[must_use]
    pub const fn audit_runs(&self) -> u32 {
        self.audit_runs
    }

    /// The quiet points each audit run follows past the merge.
    #[must_use]
    pub const fn audit_steps(&self) -> u32 {
        self.audit_steps
    }

    /// The most faults in a run.
    #[must_use]
    pub const fn fault_budget(&self) -> u32 {
        self.faults
    }

    /// The most departures from the first order in a run; `None` when
    /// unbounded.
    #[must_use]
    pub const fn order_budget(&self) -> Option<u32> {
        self.orders
    }

    /// The most steps in a run.
    #[must_use]
    pub const fn depth_max(&self) -> u32 {
        self.depth
    }

    /// The most distinct states.
    #[must_use]
    pub const fn states_max(&self) -> usize {
        self.states
    }

    /// The time the exploration may take.
    #[must_use]
    pub const fn time_limit(&self) -> Duration {
        self.timeout
    }

    /// Whether a step that goes on may leave the world at the digest of a
    /// quiet point the run passed ([`repeats_allowed`](Self::repeats_allowed)).
    #[must_use]
    pub const fn allows_repeats(&self) -> bool {
        self.repeats
    }

    /// Whether draws of `kind` take their usual outcome without being
    /// asked.
    #[must_use]
    pub const fn is_usual(&self, kind: Kind) -> bool {
        self.usual & kind.bit() != 0
    }

    /// The script of a run within these bounds that gives `answers`: the
    /// one [`replay`](crate::replay) runs a list with, for a test that
    /// steps a world through a list by hand.
    #[must_use]
    pub fn script(&self, answers: &[u16]) -> Script {
        let script = Script::new(answers, self.faults).usual_bits(self.usual);
        match self.orders {
            Some(n) => script.orders(n),
            None => script,
        }
    }

    /// The script of the explorer's world: no answers listed, and every
    /// decision past them recorded and answered 0, or from an audit run's
    /// seed while one follows the world on.
    pub(crate) fn branching(&self) -> Script {
        self.script(&[]).branching(past_the_list)
    }
}
