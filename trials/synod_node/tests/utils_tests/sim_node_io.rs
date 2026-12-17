// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The I/O of one node on Longshore's simulator.

use longshore_common::io::{
    BufId, Completions, FileSlot, Io, Limits, Op, OpenFlags, Token, ENOENT,
};
use longshore_common::sim::{DiskConfig, Faults, PlacedFault, SimIo};
use synod_node::{DiskOp, Finished, NodeIo, RECORD};

/// The file that is read or written, and the directory.
const FILE: FileSlot = FileSlot::new(0);
const DIRECTORY: FileSlot = FileSlot::new(1);

/// The buffers of the record and of the names.
const BYTES: BufId = BufId::new(0);
const NAMES: BufId = BufId::new(1);

/// Each name in the buffer of the names: where it begins, and its length with the NUL at its end.
const ALL_NAMES: &[u8; 13] = b"/\0/node\0/new\0";
const ROOT: (u32, u32) = (0, 2);
const NODE: (u32, u32) = (2, 6);
const NEW: (u32, u32) = (8, 5);

/// Something the program did, or learnt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    Started(DiskOp),
    Finished(DiskOp, Finished),
    Sent(i32, Vec<u8>),
    Told(i32),
}

/// How a run of the program is cut off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crash {
    /// The process ends. The system keeps what was written.
    Process,
    /// The machine loses power. What was not synced may be gone.
    Power,
}

/// A simulated disk, and a record of what happened.
pub struct SimNodeIo {
    sim: SimIo,
    out: Completions,
    /// The operation under way, and which of its calls to the system is.
    under_way: Option<(DiskOp, usize)>,
    /// How many calls the simulator was given: it counts them to place a fault.
    given: u64,
    log: Vec<Happened>,
}

impl SimNodeIo {
    /// An empty disk. `seed` decides what a power loss keeps.
    pub fn new(seed: u64) -> Self {
        let size = u32::try_from(RECORD).unwrap();
        let limits = Limits::BASE
            .with_buffers(2)
            .with_buffer_size(size)
            .with_files_max(2)
            .with_ops_max(2);
        let mut sim = SimIo::new(limits, seed, Faults::default());
        sim.setup_disk(
            DiskConfig::BASE
                .with_max_files(4)
                .with_max_bytes_per_file(RECORD)
                .with_max_name_len(16)
                .with_write_log_entries(16)
                .with_write_log_bytes(16 * RECORD)
                .with_sector_size(512),
        );
        Self {
            sim,
            out: Completions::new(2),
            under_way: None,
            given: 0,
            log: Vec::new(),
        }
    }

    /// Places `fault` on the `nth` call to the system from now on, counted from 1.
    pub fn place_fault(&mut self, nth: u64, fault: PlacedFault) {
        self.sim.place_disk_fault(self.given + nth, fault);
    }

    /// Cuts the program off. What was under way is gone.
    pub fn crash(&mut self, crash: Crash) {
        match crash {
            Crash::Process => self.sim.process_exit(),
            Crash::Power => self.sim.power_loss(),
        }
        self.under_way = None;
        while self.out.pop().is_some() {}
    }

    /// What has happened since this was last asked.
    pub fn happened(&mut self) -> Vec<Happened> {
        std::mem::take(&mut self.log)
    }

    /// Gives the system the call that is due, if the operation has one left.
    fn submit(&mut self) -> bool {
        let due = self.under_way.and_then(|(op, at)| call(op, at));
        if let Some(call) = due {
            self.sim.buf(NAMES)[..ALL_NAMES.len()].copy_from_slice(ALL_NAMES);
            self.given += 1;
            self.sim.submit(Token::new(self.given), call).unwrap();
        }
        due.is_some()
    }
}

impl NodeIo for SimNodeIo {
    fn record(&mut self) -> &mut [u8; RECORD] {
        assert!(self.under_way.is_none(), "the bytes belong to the disk");
        self.sim.buf(BYTES).try_into().unwrap()
    }

    fn start(&mut self, op: DiskOp) {
        assert!(self.under_way.is_none(), "one operation at a time");
        self.log.push(Happened::Started(op));
        self.under_way = Some((op, 0));
        assert!(self.submit(), "every operation has a call");
    }

    fn finished(&mut self) -> Option<Finished> {
        let (op, at) = self.under_way?;
        self.sim.tick(false, &mut self.out).unwrap();
        let result = self.out.pop()?.result();
        let end = if result == whole(call(op, at)?) {
            self.under_way = Some((op, at + 1));
            if self.submit() {
                return None;
            }
            Finished::Done
        } else if result == -ENOENT && op == DiskOp::Read {
            Finished::Missing
        } else {
            Finished::Failed
        };
        self.under_way = None;
        self.log.push(Happened::Finished(op, end));
        Some(end)
    }

    fn send(&mut self, to: i32, bytes: &[u8]) {
        self.log.push(Happened::Sent(to, bytes.to_vec()));
    }

    fn tell(&mut self, decree: i32) {
        self.log.push(Happened::Told(decree));
    }
}

/// The calls to the system that make up `op`. The read is a run's first operation, so it opens the
/// directory too.
fn call(op: DiskOp, at: usize) -> Option<Op> {
    let read = OpenFlags::NONE.with_read(true);
    let write = OpenFlags::NONE.with_write(true).with_create(true);
    let close = Op::FileClose { slot: FILE };
    let calls: &[Op] = match op {
        DiskOp::Read => &[
            open(DIRECTORY, ROOT, read.with_directory(true)),
            open(FILE, NODE, read),
            Op::FileRead {
                slot: FILE,
                buf: BYTES,
                off: 0,
                len: u32::try_from(RECORD).unwrap(),
                file_off: 0,
            },
            close,
        ],
        DiskOp::Write => &[
            open(FILE, NEW, write),
            Op::FileWrite {
                slot: FILE,
                buf: BYTES,
                off: 0,
                len: u32::try_from(RECORD).unwrap(),
                file_off: 0,
            },
        ],
        DiskOp::Sync => &[sync(FILE), close],
        DiskOp::Rename => &[Op::FileRename {
            old_buf: NAMES,
            old_off: NEW.0,
            old_len: NEW.1,
            new_buf: NAMES,
            new_off: NODE.0,
            new_len: NODE.1,
        }],
        DiskOp::SyncDirectory => &[sync(DIRECTORY)],
    };
    calls.get(at).copied()
}

fn open(slot: FileSlot, name: (u32, u32), flags: OpenFlags) -> Op {
    Op::FileOpen {
        slot,
        path_buf: NAMES,
        path_off: name.0,
        path_len: name.1,
        flags,
    }
}

fn sync(slot: FileSlot) -> Op {
    Op::FileSync {
        slot,
        datasync: false,
    }
}

/// What the system returns if it has done the whole of `call`.
fn whole(call: Op) -> i32 {
    if matches!(call, Op::FileRead { .. } | Op::FileWrite { .. }) {
        i32::try_from(RECORD).unwrap()
    } else {
        0
    }
}
