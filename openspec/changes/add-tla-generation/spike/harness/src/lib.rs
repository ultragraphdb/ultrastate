// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Spike v2: the Synod cluster of generated `no_std` priests, explored by ultrastate_sweep and
//! held to the TLA+ specification through tla-rs.
pub mod checks;
pub mod cluster;
#[cfg(not(feature = "buggy"))]
pub use synod_core as priest;
#[cfg(feature = "buggy")]
pub use synod_core_buggy as priest;
pub mod priest_value;
