// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! What the frontier's market holds behind its lock.

use crate::Bound;
use std::collections::VecDeque;

/// The batches of jobs on offer, the threads that may still share some,
/// and why the market closed.
pub(crate) struct Market<Job> {
    /// Whether threads may still take or share jobs.
    pub(crate) open: bool,
    /// The threads of the run.
    pub(crate) threads: usize,
    /// The threads not waiting for a batch.
    pub(crate) working: usize,
    /// The batches on offer: in breadth-first order, the level being
    /// searched.
    pub(crate) batches: Vec<VecDeque<Job>>,
    /// In breadth-first order, the batches of the next level, offered once
    /// every thread has run out of jobs of the current one.
    pub(crate) next: Vec<VecDeque<Job>>,
    /// The bound at which a thread stopped the market, if one did.
    pub(crate) stopped: Option<Bound>,
    /// Whether a thread aborted the market.
    pub(crate) aborted: bool,
}
