// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Where an exploration of a world kept its world.

/// Where an exploration of a world kept its one world, and so how it went
/// back to a quiet point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kept {
    /// In this thread's arena, put back as bytes ([`explore`](crate::explore)).
    InArena,
    /// On the heap, put back by clone ([`explore_cloned`](crate::explore_cloned)).
    ByClone,
    /// On the heap, rebuilt and its steps run again from the start
    /// ([`explore_replayed`](crate::explore_replayed)).
    ByReplay,
}
