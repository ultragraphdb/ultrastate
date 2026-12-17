// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The trait `NodeIo`.

use crate::{DiskOp, Finished, RECORD};

/// The disk and the network of one node.
///
/// One disk operation is under way at a time. Starting it and learning its end are two calls, so
/// nothing waits inside the program.
///
/// The disk has to return what it has confirmed: the program cannot tell a damaged record from a
/// whole one. Where the data matter, use a file system that checks its blocks, on more than one disk.
pub trait NodeIo {
    /// The bytes that the next write takes, and that the last read has filled. Not to be touched
    /// while an operation is under way.
    fn record(&mut self) -> &mut [u8; RECORD];

    /// Starts `op`. No other operation is under way.
    fn start(&mut self, op: DiskOp);

    /// How the operation under way ended, once; `None` while it runs.
    fn finished(&mut self) -> Option<Finished>;

    /// Sends `bytes` to node `to`, which may be this node. They may arrive late, twice, or never.
    fn send(&mut self, to: i32, bytes: &[u8]);

    /// Tells whoever waits for it the decree that was decided. It may be told more than once.
    fn tell(&mut self, decree: i32);
}
