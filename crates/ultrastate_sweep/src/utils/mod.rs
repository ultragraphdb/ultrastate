// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checker's machinery: fingerprints, the pool of work, and the
//! threads that sweep the state space; the walk over one world, its
//! replays, and explorations side by side.

#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) mod arena_keeper;
pub(crate) mod broke;
pub(crate) mod clone_keeper;
pub(crate) mod cover;
pub(crate) mod end;
pub(crate) mod entry;
pub(crate) mod explore;
pub(crate) mod fair;
pub(crate) mod fingerprint;
pub(crate) mod first;
pub(crate) mod follow;
pub(crate) mod frame;
pub(crate) mod key_hasher;
pub(crate) mod liveness;
pub(crate) mod order;
pub(crate) mod panic_message;
pub(crate) mod plan;
pub(crate) mod pool;
pub(crate) mod pos;
pub(crate) mod replay;
pub(crate) mod replay_copy;
pub(crate) mod replay_keeper;
pub(crate) mod run;
pub(crate) mod seeded;
pub(crate) mod shortest;
pub(crate) mod side_by_side;
pub(crate) mod snap;
pub(crate) mod stock;
pub(crate) mod sweep;
pub(crate) mod tally;
pub(crate) mod trail;
pub(crate) mod unwind_guard;
pub(crate) mod walk;
pub(crate) mod watch;
pub(crate) mod world_fns;
pub(crate) mod world_state;
