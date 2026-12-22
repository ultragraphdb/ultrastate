// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The types of the crate.

#[cfg(all(unix, target_pointer_width = "64"))]
#[expect(
    unsafe_code,
    reason = "the arena: a global allocator over mapped regions"
)]
mod arena;
#[cfg(all(unix, target_pointer_width = "64"))]
mod arena_copy;
#[cfg(all(unix, target_pointer_width = "64"))]
#[expect(
    unsafe_code,
    reason = "the arena: a world copied and put back as bytes"
)]
mod arena_world;
mod bound;
mod bounds;
mod call;
mod checker;
mod checker_builder;
mod covering_report;
mod covering_search;
mod discovery_classification;
mod expectation;
mod explore_report;
mod fairness;
mod kept;
mod linearizability_tester;
mod no_observer;
mod path;
mod property;
mod receipt;
mod replayed;
mod seen;
mod stepped;
mod strength;

// The chooser, its script and its random numbers, and the digest, shared
// with the simulated disk.
#[cfg(all(unix, target_pointer_width = "64"))]
pub use arena::Arena;
#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) use arena_copy::ArenaCopy;
#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) use arena_world::ArenaWorld;
pub use bound::Bound;
pub use bounds::Bounds;
pub use checker::Checker;
pub use checker_builder::CheckerBuilder;
pub use covering_report::CoveringReport;
pub use covering_search::CoveringSearch;
pub use discovery_classification::DiscoveryClassification;
pub use expectation::Expectation;
pub use explore_report::ExploreReport;
pub use fairness::{ActionClass, Fairness};
pub use kept::Kept;
pub use linearizability_tester::LinearizabilityTester;
pub use no_observer::NoObserver;
pub use path::Path;
pub use property::{Condition, Property};
pub use receipt::Receipt;
pub use replayed::Replayed;
pub use seen::{Seen, SEEN_MOST};
pub use stepped::Stepped;
pub use strength::Strength;
pub use ultrastate_sim::{Asked, Chooser, Decision, Digester, Fault, Kind, Prng, Script};
