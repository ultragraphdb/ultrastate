// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! One shard of a machine's coverage counters.

use core::sync::atomic::AtomicU64;

/// The counters of the threads that count in one shard, aligned to 128
/// bytes so that no two shards share a cache line of 64 or 128 bytes.
#[repr(align(128))]
#[derive(Debug)]
pub(crate) struct CoverShard<const R: usize, const U: usize> {
    /// A counter for each row.
    pub(crate) rows: [AtomicU64; R],
    /// A counter for each pair of a leaf state and a signal.
    pub(crate) unhandled: [AtomicU64; U],
}

impl<const R: usize, const U: usize> CoverShard<R, U> {
    /// A shard at zero.
    pub(crate) const fn new() -> Self {
        CoverShard {
            rows: [const { AtomicU64::new(0) }; R],
            unhandled: [const { AtomicU64::new(0) }; U],
        }
    }
}
