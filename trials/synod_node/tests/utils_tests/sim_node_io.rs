// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The I/O of one node on Longshore's simulator.

use super::calls::{
    call, close, create, open, read, sync, whole, write, ALL_NAMES, BYTES, DIRECTORY, FILE, NAMES,
    NEW, NODE, ROOT,
};
use super::Disk;
use longshore_common::io::{Completions, Io, Limits, Op, OpenFlags, Token, ENOENT};
use longshore_common::sim::choose::{Chooser, Kind};
use longshore_common::sim::digest::{Digest, Digester};
use longshore_common::sim::{DiskConfig, Faults, PlacedFault, SimIo};
use synod_node::{DiskOp, Finished, NodeIo, RECORD};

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
    sim: SimIo,
    out: Completions,
    /// The operation under way, and which of its calls to the system is.
    under_way: Option<(DiskOp, usize)>,
    /// How many calls the simulator was given: it counts them to place a fault.
    given: u64,
    /// Whether the chooser may have one of the program's calls fail.
    may_fail: bool,
    strike: Option<Strike>,
    log: Vec<Happened>,
}

impl SimNodeIo {
    /// An empty disk. `seed` decides what a power loss keeps.
    pub fn new(seed: u64) -> Self {
        Self::on(&Disk::default(), Chooser::seeded(seed), false)
    }

    /// A disk that surely holds `disk`. `chooser` decides what a power loss keeps, and which call
    /// fails if one may.
    pub fn on(disk: &Disk, chooser: Chooser, may_fail: bool) -> Self {
        let size = u32::try_from(RECORD).unwrap();
        let limits = Limits::BASE
            .with_buffers(2)
            .with_buffer_size(size)
            .with_files_max(2)
            .with_ops_max(2);
        let mut sim = SimIo::with_chooser(limits, 0, Faults::default(), chooser);
        sim.setup_disk(
            DiskConfig::BASE
                .with_max_files(8)
                .with_max_bytes_per_file(RECORD)
                .with_max_name_len(16)
                .with_write_log_entries(16)
                .with_write_log_bytes(16 * RECORD)
                .with_sector_size(512),
        );
        sim.buf(NAMES)[..ALL_NAMES.len()].copy_from_slice(ALL_NAMES);
        let mut io = Self {
            sim,
            out: Completions::new(2),
            under_way: None,
            given: 0,
            may_fail,
            strike: None,
            log: Vec::new(),
        };
        io.install(disk);
        io
    }

    fn install(&mut self, disk: &Disk) {
        for (name, content) in [(NODE, &disk.record), (NEW, &disk.new)] {
            if let Some(bytes) = content {
                assert_eq!(self.ask(create(name)), 0);
                if !bytes.is_empty() {
                    self.sim.buf(BYTES)[..bytes.len()].copy_from_slice(bytes);
                    let written = self.ask(write(bytes.len()));
                    assert_eq!(usize::try_from(written), Ok(bytes.len()));
                }
                assert_eq!((self.ask(sync(FILE)), self.ask(close(FILE))), (0, 0));
            }
        }
        self.open_directory();
        assert_eq!(
            (self.ask(sync(DIRECTORY)), self.ask(close(DIRECTORY))),
            (0, 0)
        );
        self.sim.buf(BYTES).fill(0);
    }

    /// Opens the directory, as a program that is running has done.
    pub fn open_directory(&mut self) {
        let flags = OpenFlags::NONE.with_read(true).with_directory(true);
        assert_eq!(self.ask(open(DIRECTORY, ROOT, flags)), 0);
    }

    /// What the system shows of the disk now. No operation is under way.
    pub fn observe(&mut self) -> Disk {
        let kept = self.sim.buf(BYTES).to_vec();
        let mut show = |name| {
            let opened = self.ask(open(FILE, name, OpenFlags::NONE.with_read(true)));
            if opened == -ENOENT {
                return None;
            }
            assert_eq!(opened, 0);
            let length = usize::try_from(self.ask(read())).unwrap();
            assert_eq!(self.ask(close(FILE)), 0);
            Some(self.sim.buf(BYTES)[..length].to_vec())
        };
        let disk = Disk {
            record: show(NODE),
            new: show(NEW),
        };
        self.sim.buf(BYTES).copy_from_slice(&kept);
        disk
    }

    /// One call to the system beside the program's, done at once and never failing.
    fn ask(&mut self, call: Op) -> i32 {
        assert!(self.under_way.is_none(), "one operation at a time");
        self.submit(call);
        self.sim.tick(false, &mut self.out).unwrap();
        self.out.pop().unwrap().result()
    }

    fn submit(&mut self, call: Op) {
        self.given += 1;
        self.sim.submit(Token::new(self.given), call).unwrap();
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
        // A new process begins with clean buffers.
        self.sim.buf(BYTES).fill(0);
        self.sim.buf(NAMES)[..ALL_NAMES.len()].copy_from_slice(ALL_NAMES);
    }

    /// What has happened since this was last asked.
    pub fn happened(&mut self) -> Vec<Happened> {
        std::mem::take(&mut self.log)
    }

    /// Whether an operation of the program is under way.
    pub fn is_busy(&self) -> bool {
        self.under_way.is_some()
    }

    /// Whether a call may still fail.
    pub fn may_fail(&self) -> bool {
        self.may_fail
    }

    /// The call that the chooser let fail, once.
    pub fn strike(&mut self) -> Option<Strike> {
        self.strike.take()
    }

    pub fn chooser(&self) -> &Chooser {
        self.sim.chooser()
    }

    pub fn chooser_mut(&mut self) -> &mut Chooser {
        self.sim.chooser_mut()
    }

    /// Gives the system the call that is due, if the operation has one left.
    fn submit_due(&mut self) -> bool {
        let Some((op, at, due)) = self
            .under_way
            .and_then(|(op, at)| Some((op, at, call(op, at)?)))
        else {
            return false;
        };
        if self.may_fail {
            let fault = match self.sim.chooser_mut().below(Kind::Act, 3) {
                0 => None,
                1 => Some(PlacedFault::Fail),
                _ => Some(PlacedFault::FailAfter),
            };
            if let Some(fault) = fault {
                self.place_fault(1, fault);
                self.may_fail = false;
                self.strike = Some(Strike {
                    op,
                    call: at,
                    done: fault == PlacedFault::FailAfter,
                });
            }
        }
        self.submit(due);
        true
    }
}

impl Digest for SimNodeIo {
    fn digest(&self, d: &mut Digester) {
        self.sim.digest(d);
        d.add(&(self.under_way, self.may_fail, self.strike));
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
        assert!(self.submit_due(), "every operation has a call");
    }

    fn finished(&mut self) -> Option<Finished> {
        let (op, at) = self.under_way?;
        self.sim.tick(false, &mut self.out).unwrap();
        let result = self.out.pop()?.result();
        let end = if result == whole(call(op, at)?) {
            self.under_way = Some((op, at + 1));
            if self.submit_due() {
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
