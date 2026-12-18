// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The work a run's threads share, behind the pool's lock.

use crate::utils::end::End;

/// The batches of states on offer, and what the threads are doing.
pub(crate) struct Stock<J> {
    /// The batches to take now: depth first, any; breadth first, the level being searched.
    pub(crate) now: Vec<Vec<J>>,
    /// Breadth first, the batches of the next level, offered once no thread holds a state of
    /// the current one.
    pub(crate) later: Vec<Vec<J>>,
    /// The threads that hold work, or have not asked for any yet.
    pub(crate) busy: usize,
    pub(crate) end: End,
}
