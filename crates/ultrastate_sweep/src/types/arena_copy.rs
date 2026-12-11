// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A copy of a world kept in the arena.

use std::mem::MaybeUninit;

/// A copy of the bytes of a thread's arena in use, saved from one world
/// ([`ArenaWorld::save`](crate::types::ArenaWorld::save)) and put back only
/// into it.
#[derive(Debug, Default)]
pub(crate) struct ArenaCopy {
    /// The bytes, those never written included.
    pub(in crate::types) bytes: Vec<MaybeUninit<u8>>,
    /// The build of the world they were saved from.
    pub(in crate::types) build: u64,
}
