// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A state on the frontier, with what its visit needs.

use crate::utils::eventually_bits::EventuallyBits;
use crate::utils::trail::Trail;

/// A state to visit, the action indices of the path to it, the `eventually`
/// properties no state of that path satisfied, and its depth.
pub(crate) struct Job<S> {
    pub(crate) state: S,
    pub(crate) path: Trail,
    pub(crate) ebits: EventuallyBits,
    pub(crate) depth: usize,
}
