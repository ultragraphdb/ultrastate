// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The counts a checker thread keeps over one block of states.

/// The events and steps a thread counted in a block, added to the run's
/// counts when the block ends.
#[derive(Default)]
pub(crate) struct BlockCounts {
    pub(crate) events: usize,
    pub(crate) steps: usize,
}
