// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a run visited, counted.

mod receipt_display;

use std::time::Duration;

/// The counts of a run.
///
/// A state is *visited* when its properties are evaluated; a visited state
/// is *expanded* when its actions are asked for. Each action an expanded
/// state offers is an *event*; an event whose next state exists and lies
/// within the model's boundary is a *step*.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Receipt {
    states: usize,
    events: usize,
    steps: usize,
    depth: usize,
    elapsed: Duration,
}

impl Receipt {
    /// A receipt of `states` visited, `events` offered, `steps` taken, the
    /// greatest `depth` visited, and the time `elapsed`.
    #[must_use]
    pub const fn new(
        states: usize,
        events: usize,
        steps: usize,
        depth: usize,
        elapsed: Duration,
    ) -> Self {
        Self {
            states,
            events,
            steps,
            depth,
            elapsed,
        }
    }

    /// The distinct states visited (with symmetry, the distinct
    /// representatives).
    #[must_use]
    pub const fn states(&self) -> usize {
        self.states
    }

    /// The actions offered by the expanded states.
    #[must_use]
    pub const fn events(&self) -> usize {
        self.events
    }

    /// The events whose next state exists and lies within the boundary.
    #[must_use]
    pub const fn steps(&self) -> usize {
        self.steps
    }

    /// The most steps from an initial state to a visited state along the
    /// path the search took to it. Breadth first, that path is a shortest
    /// one, so the depth is the greatest distance of a visited state from
    /// the initial states. Depth first, it is the path the search followed.
    #[must_use]
    pub const fn depth(&self) -> usize {
        self.depth
    }

    /// The time from the start of the run to the receipt.
    #[must_use]
    pub const fn elapsed(&self) -> Duration {
        self.elapsed
    }
}
