// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The I/O of one node on the simulated disk of `ultrastate_sim`, by plain calls.

use super::calls::{call, whole, Call, DIRECTORY, FILE, NEW, NODE, ROOT};
use super::Disk;
use longshore_common::digest::{Digest, Digester};
use std::hash::Hasher;
use synod_node::{DiskOp, Finished, NodeIo, RECORD};
use ultrastate_sim::{Chooser, Contents, DiskConfig, DiskError, Kind, OpenFlags, PlacedFault};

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

/// A call to the system that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Strike {
    pub op: DiskOp,
    /// Which of the operation's calls, counted from 0.
    pub call: usize,
    /// Whether it did its work nevertheless.
    pub done: bool,
}

/// A simulated disk, and a record of what happened.
pub struct SimNodeIo {
    disk: ultrastate_sim::Disk,
    chooser: Chooser,
    /// The bytes that the next write takes, and that the last read has filled.
    record: [u8; RECORD],
    /// The operation under way, and which of its calls is due.
    under_way: Option<(DiskOp, usize)>,
    /// How many calls the disk was given, the one due included: it numbers them to place a fault.
    given: u64,
    /// Whether the chooser may have one of the program's calls fail.
    may_fail: bool,
    strike: Option<Strike>,
    log: Vec<Happened>,
}

impl SimNodeIo {
    /// The disk of every node: room for the two files and the directory open at once, and for more
    /// unsynced writes and changes to the directory than a run makes.
    pub const DISK: DiskConfig = DiskConfig::BASE
        .with_max_files(8)
        .with_max_bytes_per_file(RECORD)
        .with_max_name_len(16)
        .with_write_log_entries(16)
        .with_write_log_bytes(16 * RECORD)
        .with_sector_size(512)
        .with_handles(2);

    /// An empty disk. `seed` decides what a power loss keeps.
    pub fn new(seed: u64) -> Self {
        Self::on(&Disk::default(), Self::DISK, Chooser::seeded(seed), false)
    }

    /// A disk of `config` that surely holds `disk`. `chooser` decides what a power loss keeps, and
    /// which call fails if one may.
    pub fn on(disk: &Disk, config: DiskConfig, chooser: Chooser, may_fail: bool) -> Self {
        let mut contents = Contents::new(config);
        for (name, content) in [(NODE, &disk.record), (NEW, &disk.new)] {
            if let Some(bytes) = content {
                contents.add_file(name, bytes).unwrap();
            }
        }
        Self {
            disk: ultrastate_sim::Disk::from_contents(config, &contents).unwrap(),
            chooser,
            record: [0; RECORD],
            under_way: None,
            given: 0,
            may_fail,
            strike: None,
            log: Vec::new(),
        }
    }

    /// Opens the directory, as a program that is running has done.
    pub fn open_directory(&mut self) {
        assert!(self.under_way.is_none(), "one operation at a time");
        let flags = OpenFlags::NONE.with_read(true).with_directory(true);
        let opened = self.run(Call::Open(DIRECTORY, ROOT, flags));
        assert_eq!(opened, Ok(0));
    }

    /// What the system shows of the disk now. No operation is under way.
    pub fn observe(&self) -> Disk {
        let contents = self.disk.contents();
        Disk {
            record: contents.file(NODE).map(<[u8]>::to_vec),
            new: contents.file(NEW).map(<[u8]>::to_vec),
        }
    }

    /// How many unsynced writes and changes to the directory the disk has made durable for want of
    /// room. A power loss can no longer undo them, so the runs that lose them are missing.
    pub const fn forced(&self) -> u64 {
        self.disk.forced_writes() + self.disk.forced_dir_changes()
    }

    /// Places `fault` on the `nth` call to the system from now on, counted from 1.
    pub fn place_fault(&mut self, nth: u64, fault: PlacedFault) {
        self.disk.place(self.given + nth, fault);
    }

    /// Cuts the program off. What was under way is gone.
    pub fn crash(&mut self, crash: Crash) {
        match crash {
            Crash::Process => self.disk.process_exit(),
            Crash::Power => self.disk.power_loss(&mut self.chooser),
        }
        self.under_way = None;
        // A new process begins with clean buffers.
        self.record.fill(0);
    }

    /// What has happened since this was last asked.
    pub fn happened(&mut self) -> Vec<Happened> {
        std::mem::take(&mut self.log)
    }

    /// Whether an operation of the program is under way.
    pub const fn is_busy(&self) -> bool {
        self.under_way.is_some()
    }

    /// Whether a call may still fail.
    pub const fn may_fail(&self) -> bool {
        self.may_fail
    }

    /// The call that the chooser let fail, once.
    pub const fn strike(&mut self) -> Option<Strike> {
        self.strike.take()
    }

    pub const fn chooser(&self) -> &Chooser {
        &self.chooser
    }

    pub const fn chooser_mut(&mut self) -> &mut Chooser {
        &mut self.chooser
    }

    /// Numbers the call that is due, if the operation has one left, and lets the chooser decide
    /// whether it fails. The disk makes it when the program next asks whether the operation has
    /// finished, so a crash can fall between two calls.
    fn submit_due(&mut self) -> bool {
        let Some((op, at)) = self.under_way.filter(|&(op, at)| call(op, at).is_some()) else {
            return false;
        };
        self.given += 1;
        if self.may_fail {
            let fault = match self.chooser.below(Kind::Act, 3) {
                0 => None,
                1 => Some(PlacedFault::Fail),
                _ => Some(PlacedFault::FailAfter),
            };
            if let Some(fault) = fault {
                self.disk.place(self.given, fault);
                self.may_fail = false;
                self.strike = Some(Strike {
                    op,
                    call: at,
                    done: fault == PlacedFault::FailAfter,
                });
            }
        }
        true
    }

    /// Makes `due`, numbered by `given`, and returns how many bytes it read or wrote.
    fn run(&mut self, due: Call) -> Result<usize, DiskError> {
        if self.under_way.is_none() {
            // A call beside the program's: numbered too, and never failing.
            self.given += 1;
        }
        let (disk, chooser, op) = (&mut self.disk, &mut self.chooser, self.given);
        match due {
            Call::Open(handle, path, flags) => disk.open(handle, path, flags, op).map(|()| 0),
            Call::Read => disk.read(FILE, 0, &mut self.record, op, chooser),
            Call::Write => disk.write(FILE, 0, &self.record, op, chooser),
            Call::Sync(handle) => disk.sync(handle, op, chooser).map(|()| 0),
            Call::Rename => disk.rename(NEW, NODE, op).map(|()| 0),
            Call::Close(handle) => disk.close(handle, op).map(|()| 0),
        }
    }
}

/// The 128 bits that `ultrastate_sim` digests of `part`.
fn shared<T: ultrastate_sim::Digest>(part: &T) -> u128 {
    let mut d = ultrastate_sim::Digester::new();
    part.digest(&mut d);
    d.digest()
}

/// The digest of the disk holds the faults placed, with the numbers of their calls. The number of the
/// calls given matters only while a fault may still be placed by it: afterwards no call can meet a
/// fault that is not in the disk's digest already.
impl Digest for SimNodeIo {
    fn digest(&self, d: &mut Digester) {
        d.write_u128(shared(&self.disk));
        d.write_u128(shared(&self.chooser));
        d.add(&self.record);
        d.add(&(self.under_way, self.may_fail, self.strike));
        if self.may_fail {
            d.add(&self.given);
        }
    }
}

impl NodeIo for SimNodeIo {
    fn record(&mut self) -> &mut [u8; RECORD] {
        assert!(self.under_way.is_none(), "the bytes belong to the disk");
        &mut self.record
    }

    fn start(&mut self, op: DiskOp) {
        assert!(self.under_way.is_none(), "one operation at a time");
        self.log.push(Happened::Started(op));
        self.under_way = Some((op, 0));
        assert!(self.submit_due(), "every operation has a call");
    }

    fn finished(&mut self) -> Option<Finished> {
        let (op, at) = self.under_way?;
        let due = call(op, at)?;
        let result = self.run(due);
        let end = if result == Ok(whole(due)) {
            self.under_way = Some((op, at + 1));
            if self.submit_due() {
                return None;
            }
            Finished::Done
        } else if result == Err(DiskError::NotFound) && op == DiskOp::Read {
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
