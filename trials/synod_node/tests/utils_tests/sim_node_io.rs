// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The I/O of one node on Longshore's simulator.

use longshore_common::io::{
    BufId, Completions, FileSlot, Io, Limits, Op, OpenFlags, Token, ENOENT,
};
use longshore_common::sim::{DiskConfig, DiskFaults, Faults, PlacedFault, SimIo};
use synod_node::{DiskOp, Finished, NodeIo, Place, BLOCK};

/// The file of the record, in the root directory.
pub const FILE: &str = "/node";

const RECORD: FileSlot = FileSlot::new(0);
const DIRECTORY: FileSlot = FileSlot::new(1);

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
    limits: Limits,
    /// The operation under way, and the simulator's operations it still needs after this one.
    under_way: Option<(DiskOp, Option<Op>)>,
    /// How many operations the simulator was given: it counts them to place a fault.
    given: u64,
    log: Vec<Happened>,
}

impl SimNodeIo {
    /// An empty disk whose sectors have `sector` bytes. `any_sectors`: a power loss keeps or loses
    /// each sector of a write on its own. `seed` decides what is kept.
    pub fn new(seed: u64, sector: u32, any_sectors: bool) -> Self {
        let block = u32::try_from(BLOCK).unwrap();
        let limits = Limits::BASE
            .with_buffers(1)
            .with_buffer_size(block)
            .with_aligned_buffers(1)
            .with_aligned_buffer_size(block)
            .with_block_size(block)
            .with_files_max(2)
            .with_ops_max(2);
        let mut sim = SimIo::new(limits, seed, Faults::default());
        sim.setup_disk(
            DiskConfig::BASE
                .with_max_files(1)
                .with_max_bytes_per_file(2 * BLOCK)
                .with_max_name_len(16)
                .with_write_log_entries(16)
                .with_write_log_bytes(16 * BLOCK)
                .with_read_error_sectors(4)
                .with_sector_size(sector),
        );
        sim.set_disk_faults(DiskFaults::NONE.with_any_sectors(any_sectors));
        Self {
            sim,
            out: Completions::new(2),
            limits,
            under_way: None,
            given: 0,
            log: Vec::new(),
        }
    }

    /// Places `fault` on the simulator's `nth` operation from now on, counted from 1.
    pub fn place_fault(&mut self, nth: u64, fault: PlacedFault) {
        self.sim.place_disk_fault(self.given + nth, fault);
    }

    /// Flips a bit of the record's block at `place`, on the disk itself.
    pub fn damage(&mut self, place: Place, byte: usize) {
        let at = u64::try_from(place.offset() + byte).unwrap();
        self.sim.corrupt_medium_bit(FILE, at, 3).unwrap();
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

    fn submit(&mut self, op: Op) {
        self.given += 1;
        self.sim.submit(Token::new(self.given), op).unwrap();
    }

    fn open(&mut self, slot: FileSlot, path: &str, flags: OpenFlags) -> Op {
        let path_buf = BufId::new(0);
        // Each path has its own part of the buffer, for the two are opened one after the other.
        let path_off = slot.get() * 64;
        let from = usize::try_from(path_off).unwrap();
        let bytes = &mut self.sim.buf(path_buf)[from..];
        bytes[..path.len()].copy_from_slice(path.as_bytes());
        bytes[path.len()] = 0;
        Op::FileOpen {
            slot,
            path_buf,
            path_off,
            path_len: u32::try_from(path.len() + 1).unwrap(),
            flags,
        }
    }

    fn open_record(&mut self, create: bool) -> Op {
        let flags = OpenFlags::NONE.with_read(true).with_write(true);
        self.open(RECORD, FILE, flags.with_direct(true).with_create(create))
    }
}

impl NodeIo for SimNodeIo {
    fn block(&mut self) -> &mut [u8; BLOCK] {
        assert!(self.under_way.is_none(), "the block belongs to the disk");
        let buffer = self.limits.aligned(0);
        self.sim.buf(buffer).try_into().unwrap()
    }

    fn start(&mut self, op: DiskOp) {
        assert!(self.under_way.is_none(), "one operation at a time");
        let (buf, len) = (self.limits.aligned(0), u32::try_from(BLOCK).unwrap());
        let file_off = |place: Place| u64::try_from(place.offset()).unwrap();
        let (first, then) = match op {
            DiskOp::Create => {
                let flags = OpenFlags::NONE.with_read(true).with_directory(true);
                let directory = self.open(DIRECTORY, "/", flags);
                (directory, Some(self.open_record(true)))
            }
            DiskOp::Open => (self.open_record(false), None),
            DiskOp::Read(place) => {
                let read = Op::FileRead {
                    slot: RECORD,
                    buf,
                    off: 0,
                    len,
                    file_off: file_off(place),
                };
                (read, None)
            }
            DiskOp::Write(place) => {
                let write = Op::FileWrite {
                    slot: RECORD,
                    buf,
                    off: 0,
                    len,
                    file_off: file_off(place),
                };
                (write, None)
            }
            DiskOp::Sync | DiskOp::SyncDirectory => {
                let sync = Op::FileSync {
                    slot: if op == DiskOp::Sync {
                        RECORD
                    } else {
                        DIRECTORY
                    },
                    datasync: false,
                };
                (sync, None)
            }
        };
        self.log.push(Happened::Started(op));
        self.under_way = Some((op, then));
        self.submit(first);
    }

    fn finished(&mut self) -> Option<Finished> {
        let (op, then) = self.under_way?;
        self.sim.tick(false, &mut self.out).unwrap();
        let result = self.out.pop()?.result();
        let whole = match op {
            DiskOp::Read(_) | DiskOp::Write(_) => i32::try_from(BLOCK).unwrap(),
            DiskOp::Create | DiskOp::Open | DiskOp::Sync | DiskOp::SyncDirectory => 0,
        };
        if result == whole {
            if let Some(next) = then {
                self.under_way = Some((op, None));
                self.submit(next);
                return None;
            }
        }
        let end = match result {
            r if r == whole => Finished::Done,
            r if r == -ENOENT && op == DiskOp::Open => Finished::Missing,
            _ => Finished::Failed,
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
