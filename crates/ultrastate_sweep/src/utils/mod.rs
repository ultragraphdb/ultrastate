// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The checker's machinery: fingerprints, the frontier's market, and the
//! threads that sweep the state space.

pub(crate) mod eventually_bits;
pub(crate) mod fingerprint;
pub(crate) mod job;
pub(crate) mod job_broker;
pub(crate) mod model_fns;
pub(crate) mod no_op;
pub(crate) mod order_free_hash;
pub(crate) mod register_client;
pub(crate) mod settings;
pub(crate) mod shared;
pub(crate) mod sweep;
pub(crate) mod trail;
