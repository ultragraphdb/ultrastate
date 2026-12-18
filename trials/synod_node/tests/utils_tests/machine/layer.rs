// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What all runs of one layer of the exploration share.

use super::{Doing, Root};
use crate::utils_tests::{Arrivals, ClusterRun, SimNodeIo, Strike};
use std::collections::HashSet;
use std::sync::Mutex;
use ultrastate_sim::{DiskConfig, Script};

/// What the runs have come to.
#[derive(Debug, Default)]
pub struct Found {
    pub roots: HashSet<Root>,
    /// The calls that failed, and what the program was doing then.
    pub strikes: HashSet<(Doing, Strike)>,
}

/// What may happen to the machine, and what was found.
#[derive(Debug)]
pub struct Layer {
    pub me: i32,
    pub arrivals: Arrivals,
    pub cluster: &'static ClusterRun,
    /// The most events in a piece.
    pub events: u32,
    /// The most ends of the process in a row, without a power loss or a rest between them.
    pub exits: u32,
    /// The machine's disk.
    pub disk: DiskConfig,
    pub found: Mutex<Found>,
}

impl Layer {
    /// Notes a root that a run has come to, unless the run goes beyond its list of answers.
    pub fn find(&self, io: &SimNodeIo, root: impl FnOnce() -> Root) {
        if !beyond(io) {
            let _new: bool = self.found.lock().unwrap().roots.insert(root());
        }
    }

    /// Notes a call that failed.
    pub fn struck(&self, io: &SimNodeIo, doing: Doing, strike: Strike) {
        if !beyond(io) {
            let _new: bool = self.found.lock().unwrap().strikes.insert((doing, strike));
        }
    }
}

fn beyond(io: &SimNodeIo) -> bool {
    io.chooser().script().is_some_and(Script::overrun)
}
