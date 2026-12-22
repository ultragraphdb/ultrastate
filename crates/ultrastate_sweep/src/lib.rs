// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! An explorer of a model's states, exhaustive by construction.
//!
//! A [`Model`] gives its initial states, the actions each state offers and
//! the state each action leads to, and the [`Property`]s to check.
//! [`Model::checker`] gives a [`CheckerBuilder`]; a run started from it
//! ([`CheckerBuilder::spawn_bfs`], [`CheckerBuilder::spawn_dfs`]) visits
//! every state reachable within the model's boundary, or ends at a
//! [`Bound`] it was given and says so: [`Checker::outcome`] returns a
//! [`Receipt`] of the states visited, the events offered and the steps
//! taken, or [`SweepError::Bounded`] naming the bound. No run ends because
//! each property has a discovery.
//!
//! A model too large for a full run, some of whose states stand for others, is a [`Covering`]
//! model: a [`CoveringSearch`] leaves the covered states out and names the properties that its
//! result covers.
//!
//! A concurrent history is checked against a [`SequentialSpec`] by a
//! [`LinearizabilityTester`].
//!
//! A world of real code, a [`Scenario`], is explored on one world, kept in
//! the [`Arena`] ([`explore`]), cloned ([`explore_cloned`]) or replayed
//! ([`explore_replayed`]): every answer to every random decision its
//! [`Chooser`] is asked, within its [`Bounds`], states merged by a digest
//! and each first merge audited. A failure gives
//! the shortest list of answers, which [`replay`] replays as an ordinary
//! test; [`side_by_side`] runs several explorations, one to a core.
//!
//! # Acknowledgements
//!
//! The model checker is built on [stateright](https://github.com/stateright/stateright) 0.31,
//! by Jonathan Nadal and the Stateright contributors. Its design and API, its properties, its
//! search and symmetry reduction, and the linearizability and sequential-consistency testers
//! are stateright's; its actor framework was ported and later removed as unused. The code is
//! UltraState's own implementation of that design; stateright's MIT licence is in
//! `LICENSE-stateright`. The world explorer follows Longshore's explorer.

#![deny(unsafe_code)]

mod errors;
mod traits;
mod types;
mod utils;

pub use errors::{ExploreError, SweepError};
pub use traits::{
    ConsistencyTester, Covering, Digest, ExpansionObserver, KeptInArena, Model, Representative,
    Scenario, SequentialSpec,
};
#[cfg(all(unix, target_pointer_width = "64"))]
pub use types::Arena;
pub use types::{
    ActionClass, Asked, Bound, Bounds, Checker, CheckerBuilder, Chooser, Condition, CoveringReport,
    CoveringSearch, Decision, Digester, DiscoveryClassification, Expectation, ExploreReport,
    Fairness, Fault, Kept, Kind, LinearizabilityTester, NoObserver, Path, Prng, Property, Receipt,
    Replayed, Script, Seen, Stepped, Strength, SEEN_MOST,
};
pub use utils::explore::{explore, explore_cloned, explore_replayed};
pub use utils::replay::replay;
pub use utils::side_by_side::{side_by_side, side_by_side_on};
pub use utils::world_fns::{NO_CYCLE, PANICKED, SETTLED};
