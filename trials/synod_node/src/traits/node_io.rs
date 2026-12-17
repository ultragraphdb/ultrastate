// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The trait `NodeIo`.

use crate::{DiskOp, Finished, BLOCK};

/// The disk and the network of one node.
///
/// One disk operation is under way at a time. Starting it and learning its end are two calls, so
/// nothing waits inside the program.
pub trait NodeIo {
    /// The block that the next write takes its bytes from, and that the last read has filled. It is
    /// aligned as direct I/O needs. Not to be touched while an operation is under way.
    fn block(&mut self) -> &mut [u8; BLOCK];

    /// Starts `op`. No other operation is under way.
    ///
    /// Reads and writes must reach the disk itself: a read that the system answers from its memory
    /// shows what was written, even if the disk has lost it.
    fn start(&mut self, op: DiskOp);

    /// How the operation under way ended, once; `None` while it runs.
    fn finished(&mut self) -> Option<Finished>;

    /// Sends `bytes` to node `to`, which may be this node. They may arrive late, twice, or never.
    fn send(&mut self, to: i32, bytes: &[u8]);

    /// Tells whoever waits for it the decree that was decided. It may be told more than once.
    fn tell(&mut self, decree: i32);
}
