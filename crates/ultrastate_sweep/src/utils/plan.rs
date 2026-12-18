// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a run was asked to do.

use crate::utils::order::Order;
use std::time::Duration;

/// A function from a state to the representative of its class under symmetry.
pub(crate) type Representation<S> = fn(&S) -> S;

/// The order, the symmetry, the bounds and the threads of a run.
pub(crate) struct Plan<S> {
    pub(crate) order: Order,
    pub(crate) symmetry: Option<Representation<S>>,
    pub(crate) max_states: Option<usize>,
    pub(crate) max_depth: Option<usize>,
    pub(crate) timeout: Option<Duration>,
    pub(crate) threads: usize,
}
