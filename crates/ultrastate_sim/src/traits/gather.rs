// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The pieces of one write.

/// The pieces of one write, in the order they go to the file: a gathered
/// write such as `pwritev(2)`, which meets one fault and is synced once.
/// The disk reads each piece when the write takes place, so an adapter can
/// hand over its buffers without copying them first.
pub trait Gather {
    /// How many pieces there are.
    fn pieces(&self) -> usize;

    /// Piece `i`, for `i` in `0..pieces()`.
    fn piece(&self, i: usize) -> &[u8];
}

impl Gather for [&[u8]] {
    fn pieces(&self) -> usize {
        self.len()
    }

    fn piece(&self, i: usize) -> &[u8] {
        self[i]
    }
}

impl<const N: usize> Gather for [&[u8]; N] {
    fn pieces(&self) -> usize {
        N
    }

    fn piece(&self, i: usize) -> &[u8] {
        self[i]
    }
}
