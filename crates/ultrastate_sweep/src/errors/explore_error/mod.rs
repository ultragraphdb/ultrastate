// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`, its `Failure`),
// Apache-2.0.

//! Why an exploration of a world failed.

mod explore_error_display;

use crate::{Bound, ExploreReport};

/// Why an exploration of a world did not cover its space, or what it
/// found wrong there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExploreError {
    /// The exploration reached a bound with states left unexplored: a run
    /// cut off at the bound on depth, or the bound on states or on time.
    Bounded {
        /// The bound reached.
        bound: Bound,
        /// For the bound on depth, the shortest list of answers that runs
        /// into it; for the others, the list the walk was at.
        answers: Vec<u16>,
        /// The counts when it stopped.
        report: Box<ExploreReport>,
    },
    /// A property broke: an invariant, a run come back to a quiet point it
    /// passed ([`NO_CYCLE`](crate::NO_CYCLE)), a run ended unsettled
    /// ([`SETTLED`](crate::SETTLED)), a step that panicked
    /// ([`PANICKED`](crate::PANICKED)).
    Broken {
        /// The property's name.
        property: &'static str,
        /// The shortest list of answers that breaks it, which
        /// [`replay`](crate::replay) replays.
        answers: Vec<u16>,
    },
    /// Two lists of answers reach one digest but their worlds differ: the
    /// digest collides, or leaves out what tells them apart.
    Collision {
        /// The digest both reach.
        digest: u128,
        /// The first list to reach it.
        first: Vec<u16>,
        /// The list merged with it.
        second: Vec<u16>,
    },
    /// Two lists of answers reach one digest, but followed on alike they
    /// part: the digest leaves out what tells their worlds apart.
    Diverged {
        /// The digest both reach.
        digest: u128,
        /// The first list to reach it.
        first: Vec<u16>,
        /// The list merged with it.
        second: Vec<u16>,
        /// The seed the decisions past the merge were answered from;
        /// `None` when each was answered 0.
        seed: Option<u64>,
        /// The quiet points past the merge where they first differ.
        at: usize,
    },
    /// A list of answers did not run as it ran before: the world's steps
    /// depend on something outside it and its chooser.
    Nondeterministic {
        /// The list of answers.
        answers: Vec<u16>,
        /// The steps it was run for.
        steps: u32,
        /// How the run differed.
        reason: String,
    },
    /// No run reached this case.
    NeverReached {
        /// The case's name.
        case: &'static str,
    },
    /// The world cannot be kept in the arena.
    NoArena {
        /// Why not.
        reason: &'static str,
    },
    /// The scenario does not build its world as the explorer needs.
    Misbuilt {
        /// What is wrong.
        reason: &'static str,
    },
}

impl std::error::Error for ExploreError {}
