// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The traits of the crate.

mod consistency_tester;
mod covering;
mod expansion_observer;
mod keeper;
#[expect(unsafe_code, reason = "the promise a world kept in the arena makes")]
mod kept_in_arena;
mod model;
mod representative;
mod scenario;
mod sequential_spec;

pub use consistency_tester::ConsistencyTester;
pub use covering::Covering;
pub use expansion_observer::ExpansionObserver;
pub(crate) use keeper::Keeper;
pub use kept_in_arena::KeptInArena;
pub use model::Model;
pub use representative::Representative;
pub use scenario::Scenario;
pub use sequential_spec::SequentialSpec;
pub use ultrastate_sim::Digest;
