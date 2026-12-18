// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The order in which a run visits the states it generates.

/// Which state a thread visits next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    /// Level by level, each in the order it was generated: the first path to a state is a
    /// shortest one.
    Breadth,
    /// The state generated last: the frontier holds about one path's branches.
    Depth,
}
