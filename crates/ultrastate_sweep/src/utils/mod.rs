// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checker's machinery: fingerprints, the frontier's market, and the
//! threads that sweep the state space; the walk over one world, its
//! replays, and explorations side by side.

pub(crate) mod abort_on_panic;
#[cfg(all(unix, target_pointer_width = "64"))]
pub(crate) mod arena_keeper;
pub(crate) mod block_counts;
pub(crate) mod broke;
pub(crate) mod clone_keeper;
pub(crate) mod explore;
pub(crate) mod fair;
pub(crate) mod fingerprint;
pub(crate) mod first;
pub(crate) mod follow;
pub(crate) mod frame;
pub(crate) mod job;
pub(crate) mod job_broker;
pub(crate) mod liveness;
pub(crate) mod market;
pub(crate) mod model_fns;
pub(crate) mod no_op;
pub(crate) mod order_free_hash;
pub(crate) mod panic_message;
pub(crate) mod pos;
pub(crate) mod register_client;
pub(crate) mod replay;
pub(crate) mod replay_copy;
pub(crate) mod replay_keeper;
pub(crate) mod settings;
pub(crate) mod shared;
pub(crate) mod shortest;
pub(crate) mod side_by_side;
pub(crate) mod snap;
pub(crate) mod sweep;
pub(crate) mod tally;
pub(crate) mod trail;
pub(crate) mod walk;
pub(crate) mod watch;
pub(crate) mod world_fns;
pub(crate) mod world_state;
