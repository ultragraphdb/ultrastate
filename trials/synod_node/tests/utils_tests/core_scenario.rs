// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Level 0 in Longshore's explorer.

use super::Arrivals;
use longshore_common::sim::choose::{Chooser, Kind};
use longshore_common::sim::digest::Digester;
use longshore_explore::{Bounds, Scenario, Seen, Stepped};
use paxos_single::{init_node, step, Event, Node};
use std::sync::Arc;

/// Node `me` without a program or a disk: the explorer picks among the events of `arrivals` and the
/// restart.
#[derive(Clone)]
pub struct CoreScenario {
    me: i32,
    arrivals: Arc<Arrivals>,
    in_arena: bool,
    bounds: Bounds,
}

impl CoreScenario {
    /// `in_arena`: the explorer walks on one world and copies it, on one thread; otherwise it
    /// replays each state from the start, on every core.
    pub fn new(me: i32, arrivals: Arrivals, in_arena: bool, bounds: Bounds) -> Self {
        Self {
            me,
            arrivals: Arc::new(arrivals),
            in_arena,
            bounds,
        }
    }
}

/// The node and who picks its events.
pub struct CoreRun {
    chooser: Chooser,
    node: Node,
}

impl Scenario for CoreScenario {
    type Run = CoreRun;

    fn build(&self, chooser: Chooser) -> CoreRun {
        CoreRun {
            chooser,
            node: init_node(self.me),
        }
    }

    fn chooser<'r>(&self, run: &'r CoreRun) -> &'r Chooser {
        &run.chooser
    }

    fn step(&self, run: &mut CoreRun) -> Stepped {
        let events = self.arrivals.at(&run.node);
        let pick = run.chooser.below(Kind::Act, events.len() as u64 + 1);
        let picked = events.get(usize::try_from(pick).unwrap()).copied();
        let event = picked.unwrap_or(Event::forget());
        run.node = step(run.node, event).node();
        Stepped::Going
    }

    fn digest(&self, run: &CoreRun, d: &mut Digester) {
        d.add(&run.node);
    }

    fn seen(&self, _: &CoreRun) -> Seen {
        Seen::new().settled(true)
    }

    fn invariants(&self) -> &'static [&'static str] {
        &[]
    }

    fn cases(&self) -> &'static [&'static str] {
        &[]
    }

    fn bounds(&self) -> Bounds {
        self.bounds
    }

    fn in_arena(&self) -> bool {
        self.in_arena
    }
}
