// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls to the system behind each operation of the program.

use synod_node::{DiskOp, RECORD};
use ultrastate_sim::OpenFlags;

/// The handles of the file that is read or written, and of the directory.
pub const FILE: u32 = 0;
pub const DIRECTORY: u32 = 1;

/// The paths of the directory, of the record, and of the new record.
pub const ROOT: &[u8] = b"/";
pub const NODE: &[u8] = b"/node";
pub const NEW: &[u8] = b"/new";

/// One call to the disk. Reads and writes take the whole record, at the start of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    Open(u32, &'static [u8], OpenFlags),
    Read,
    Write,
    Sync(u32),
    /// The new record takes the name of the record.
    Rename,
    Close(u32),
}

/// The calls that make up `op`. The read is a run's first operation, so it opens the directory too. The
/// new record stays open until it has its name, whether or not it was synced.
pub fn call(op: DiskOp, at: usize) -> Option<Call> {
    let reading = OpenFlags::NONE.with_read(true);
    let calls: &[Call] = match op {
        DiskOp::Read => &[
            Call::Open(DIRECTORY, ROOT, reading.with_directory(true)),
            Call::Open(FILE, NODE, reading),
            Call::Read,
            Call::Close(FILE),
        ],
        DiskOp::Write => &[create(NEW), Call::Write],
        DiskOp::Sync => &[Call::Sync(FILE)],
        DiskOp::Rename => &[Call::Rename, Call::Close(FILE)],
        DiskOp::SyncDirectory => &[Call::Sync(DIRECTORY)],
    };
    calls.get(at).copied()
}

/// Opens `name` for writing, and creates it if it is not there.
pub const fn create(name: &'static [u8]) -> Call {
    let flags = OpenFlags::NONE.with_write(true).with_create(true);
    Call::Open(FILE, name, flags)
}

/// What the disk returns if it has done the whole of `call`: the bytes read or written, or nothing.
pub const fn whole(call: Call) -> usize {
    if matches!(call, Call::Read | Call::Write) {
        RECORD
    } else {
        0
    }
}
