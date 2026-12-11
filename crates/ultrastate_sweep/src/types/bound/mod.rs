// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bounds of a run.

mod bound_display;

use std::time::Duration;

/// A bound of a run, and its limit. A run that reaches one ends without
/// having visited every state, and its outcome names the bound
/// ([`SweepError::Bounded`](crate::SweepError::Bounded)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bound {
    /// At most this many states visited
    /// ([`CheckerBuilder::max_states`](crate::CheckerBuilder::max_states)).
    States(usize),
    /// No state expanded at this many steps from an initial state
    /// ([`CheckerBuilder::max_depth`](crate::CheckerBuilder::max_depth)).
    Depth(usize),
    /// No block of states started after this much time
    /// ([`CheckerBuilder::timeout`](crate::CheckerBuilder::timeout)).
    Time(Duration),
}
