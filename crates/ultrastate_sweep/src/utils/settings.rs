// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The settings of a run, as the checker's threads read them.

use crate::types::Representation;
use std::time::Duration;

/// The order in which the frontier is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Oldest first: with one thread, each discovery's path is a shortest.
    Breadth,
    /// Newest first: the frontier holds about one path's worth of branches.
    Depth,
}

/// The settings of a run.
pub(crate) struct Settings<S> {
    pub(crate) order: Order,
    pub(crate) symmetry: Option<Representation<S>>,
    pub(crate) max_states: Option<usize>,
    pub(crate) max_depth: Option<usize>,
    pub(crate) timeout: Option<Duration>,
    pub(crate) threads: usize,
}
