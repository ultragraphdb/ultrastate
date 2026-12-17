// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls to the system behind each operation of the program.

use longshore_common::io::{BufId, FileSlot, Op, OpenFlags};
use synod_node::{DiskOp, RECORD};

/// The file that is read or written, and the directory.
pub const FILE: FileSlot = FileSlot::new(0);
pub const DIRECTORY: FileSlot = FileSlot::new(1);

/// The buffers of the record and of the names.
pub const BYTES: BufId = BufId::new(0);
pub const NAMES: BufId = BufId::new(1);

/// Each name in the buffer of the names: where it begins, and its length with the NUL at its end.
pub const ALL_NAMES: &[u8; 13] = b"/\0/node\0/new\0";
pub const ROOT: (u32, u32) = (0, 2);
pub const NODE: (u32, u32) = (2, 6);
pub const NEW: (u32, u32) = (8, 5);

/// The calls that make up `op`. The read is a run's first operation, so it opens the directory too. The
/// new record stays open until it has its name, whether or not it was synced.
pub fn call(op: DiskOp, at: usize) -> Option<Op> {
    let reading = OpenFlags::NONE.with_read(true);
    let calls: &[Op] = match op {
        DiskOp::Read => &[
            open(DIRECTORY, ROOT, reading.with_directory(true)),
            open(FILE, NODE, reading),
            read(),
            close(FILE),
        ],
        DiskOp::Write => &[create(NEW), write(RECORD)],
        DiskOp::Sync => &[sync(FILE)],
        DiskOp::Rename => &[
            Op::FileRename {
                old_buf: NAMES,
                old_off: NEW.0,
                old_len: NEW.1,
                new_buf: NAMES,
                new_off: NODE.0,
                new_len: NODE.1,
            },
            close(FILE),
        ],
        DiskOp::SyncDirectory => &[sync(DIRECTORY)],
    };
    calls.get(at).copied()
}

pub fn open(slot: FileSlot, name: (u32, u32), flags: OpenFlags) -> Op {
    Op::FileOpen {
        slot,
        path_buf: NAMES,
        path_off: name.0,
        path_len: name.1,
        flags,
    }
}

pub fn create(name: (u32, u32)) -> Op {
    let flags = OpenFlags::NONE.with_write(true).with_create(true);
    open(FILE, name, flags)
}

pub fn read() -> Op {
    Op::FileRead {
        slot: FILE,
        buf: BYTES,
        off: 0,
        len: u32::try_from(RECORD).unwrap(),
        file_off: 0,
    }
}

pub fn write(length: usize) -> Op {
    Op::FileWrite {
        slot: FILE,
        buf: BYTES,
        off: 0,
        len: u32::try_from(length).unwrap(),
        file_off: 0,
    }
}

pub fn sync(slot: FileSlot) -> Op {
    Op::FileSync {
        slot,
        datasync: false,
    }
}

pub fn close(slot: FileSlot) -> Op {
    Op::FileClose { slot }
}

/// What the system returns if it has done the whole of `call`.
pub fn whole(call: Op) -> i32 {
    if matches!(call, Op::FileRead { .. } | Op::FileWrite { .. }) {
        i32::try_from(RECORD).unwrap()
    } else {
        0
    }
}
