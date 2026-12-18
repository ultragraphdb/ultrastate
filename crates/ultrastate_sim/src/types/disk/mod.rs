// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A simulated disk, used by plain calls.
//!
//! The rules follow UltraGraphDB's `SimStorage`, which followed Apache
//! Iggy's simulated storage; NOTICE credits both. Where they differ:
//!
//! | `SimStorage` | Here | Why |
//! |---|---|---|
//! | A power loss reverts everything to what is durable | The chooser settles each unsynced write | A real disk keeps some of them |
//! | A write of a sector or less can tear inside the sector | It is kept or dropped | A sector is written whole or not |
//! | A failed sync keeps the data for a retry | The data never becomes durable | Linux's behaviour |
//! | One rate, equal odds between faults | A rate for each fault | A test can isolate one fault |
//! | A log of every operation | A count for each fault | Nothing allocates |

mod apply_reclaim;
mod dir_change;
mod dir_change_kind;
mod disk_contents;
mod disk_digest;
mod disk_dirs;
mod disk_dirs_apply;
mod disk_dirs_block;
mod disk_faults;
mod disk_log;
mod disk_log_read;
mod disk_ns;
mod disk_open;
mod disk_ops;
mod disk_paths;
mod disk_placed;
mod disk_power;
mod disk_write;
mod inode;
mod log_entry;
mod log_kind;
mod misplaced;
mod name;
mod open_file;
mod placed_entry;
mod read_error_sector;

pub(crate) use disk_paths::normalize_into;

use crate::{DiskConfig, DiskFaultCounters, DiskFaults};
use dir_change::DirChange;
use inode::Inode;
use log_entry::LogEntry;
use misplaced::Misplaced;
use name::Name;
use open_file::OpenFile;
use placed_entry::PlacedEntry;
use read_error_sector::ReadErrorSector;
use std::cell::Cell;

/// A data slot's digest and the length it covered, kept until the slot
/// changes.
type KeptDigest = Cell<Option<(u64, u128)>>;

/// A simulated disk: files and directories, each with what is written
/// apart from what is durable, and the faults a real disk has.
///
/// Every call is plain: it does its work and returns. A call that may draw
/// is handed the [`Chooser`](crate::Chooser), so that a disk and a network
/// can draw from one; a call that a placed fault may strike is handed its
/// number, counted by the caller from 1, so that an operation submitted
/// first and finished later keeps its number. Number 0 is struck by none.
///
/// A sync of a file makes its earlier writes durable, a sync of a
/// directory its entries, and neither the other. A power loss lets the
/// chooser settle what no sync covered; the end of the process keeps
/// everything written. Unsynced changes are kept in lists of the sizes the
/// [`DiskConfig`] states; when a list is full its oldest entry becomes
/// durable, which no power loss can undo any more, and the disk counts it
/// ([`forced_writes`](Self::forced_writes),
/// [`forced_dir_changes`](Self::forced_dir_changes)).
///
/// The disk allocates when it is built, and not in a call.
#[derive(Clone)]
pub struct Disk {
    config: DiskConfig,
    faults: DiskFaults,
    placed: Box<[PlacedEntry]>,
    placed_len: usize,
    counters: DiskFaultCounters,
    forced_writes: u64,
    forced_dir_changes: u64,
    max_bytes_per_file: usize,
    mask_stride: usize,
    max_name_len: usize,
    sector_size: u32,
    max_log_entries: usize,
    inodes: Box<[Inode]>,
    data_used: Box<[bool]>,
    durable_data: Box<[u8]>,
    poisoned_data: Box<[u8]>,
    poisoned_mask: Box<[u8]>,
    poisoned_eof: Box<[Option<u64>]>,
    file_digest: Box<[KeptDigest]>,
    names: Box<[Name]>,
    name_bytes: Box<[u8]>,
    durable_names: Box<[Name]>,
    durable_name_bytes: Box<[u8]>,
    open_slots: Box<[Option<OpenFile>]>,
    log_entries: Box<[LogEntry]>,
    log_len: usize,
    log_bytes: Box<[u8]>,
    log_bytes_used: usize,
    log_arena_tail: usize,
    dir_log: Box<[DirChange]>,
    dir_log_len: usize,
    dir_arena_used: Box<[bool]>,
    dir_name_arena: Box<[u8]>,
    read_errors: Box<[ReadErrorSector]>,
    misdirected_writes: Misplaced,
    misdirected_reads: Misplaced,
    scratch_a: Box<[u8]>,
    scratch_b: Box<[u8]>,
    durable_scratch_a: Box<[u8]>,
    durable_scratch_b: Box<[u8]>,
    next_ino: u64,
}

impl Disk {
    /// An empty disk of the sizes `config` states, with no faults: the root
    /// directory alone, durable, if a path can be one byte long.
    ///
    /// # Panics
    ///
    /// When `config` cannot be built (see [`DiskConfig::sector_size`] and
    /// the sizes it lists).
    #[must_use]
    pub fn new(config: DiskConfig) -> Self {
        let total_inodes = config.validate();
        let max_files = config.max_files() as usize;
        let max_name_len = config.max_name_len();
        let max_bytes = config.max_bytes_per_file();
        let mask_stride = max_bytes.div_ceil(8);
        let dir_cap = config.dir_log_entries() as usize;
        let scratch = || vec![0u8; max_name_len].into_boxed_slice();
        let mut disk = Self {
            config,
            faults: DiskFaults::NONE,
            placed: vec![PlacedEntry::EMPTY; config.placed_faults() as usize].into_boxed_slice(),
            placed_len: 0,
            counters: DiskFaultCounters::default(),
            forced_writes: 0,
            forced_dir_changes: 0,
            max_bytes_per_file: max_bytes,
            mask_stride,
            max_name_len,
            sector_size: config.sector_size(),
            max_log_entries: config.write_log_entries() as usize,
            inodes: vec![Inode::EMPTY; total_inodes].into_boxed_slice(),
            data_used: vec![false; max_files].into_boxed_slice(),
            durable_data: vec![0u8; max_files * max_bytes].into_boxed_slice(),
            poisoned_data: vec![0u8; max_files * max_bytes].into_boxed_slice(),
            poisoned_mask: vec![0u8; max_files * mask_stride].into_boxed_slice(),
            poisoned_eof: vec![None; max_files].into_boxed_slice(),
            file_digest: vec![Cell::new(None); max_files].into_boxed_slice(),
            names: vec![Name::EMPTY; total_inodes].into_boxed_slice(),
            name_bytes: vec![0u8; total_inodes * max_name_len].into_boxed_slice(),
            durable_names: vec![Name::EMPTY; total_inodes].into_boxed_slice(),
            durable_name_bytes: vec![0u8; total_inodes * max_name_len].into_boxed_slice(),
            open_slots: vec![None; config.handles() as usize].into_boxed_slice(),
            log_entries: vec![LogEntry::EMPTY; config.write_log_entries() as usize]
                .into_boxed_slice(),
            log_len: 0,
            log_bytes: vec![0u8; config.write_log_bytes()].into_boxed_slice(),
            log_bytes_used: 0,
            log_arena_tail: 0,
            dir_log: vec![DirChange::EMPTY; dir_cap].into_boxed_slice(),
            dir_log_len: 0,
            dir_arena_used: vec![false; dir_cap].into_boxed_slice(),
            dir_name_arena: vec![0u8; dir_cap * 2 * max_name_len].into_boxed_slice(),
            read_errors: vec![ReadErrorSector::EMPTY; config.read_error_sectors() as usize]
                .into_boxed_slice(),
            misdirected_writes: Misplaced::NONE,
            misdirected_reads: Misplaced::NONE,
            scratch_a: scratch(),
            scratch_b: scratch(),
            durable_scratch_a: scratch(),
            durable_scratch_b: scratch(),
            next_ino: 1,
        };
        if max_name_len > 0 {
            disk.make_root();
        }
        disk
    }

    /// The root directory, durable.
    fn make_root(&mut self) {
        self.inodes[0] = Inode {
            used: true,
            is_dir: true,
            live_links: 1,
            durable_links: 1,
            ino: 1,
            ..Inode::EMPTY
        };
        let root = Name {
            used: true,
            len: 1,
            inode: 0,
        };
        self.names[0] = root;
        self.name_bytes[0] = b'/';
        self.durable_names[0] = root;
        self.durable_name_bytes[0] = b'/';
        self.next_ino = 2;
    }

    /// The sizes the disk was built with.
    #[must_use]
    pub const fn config(&self) -> DiskConfig {
        self.config
    }

    /// How often it injects each fault.
    #[must_use]
    pub const fn faults(&self) -> DiskFaults {
        self.faults
    }

    /// Inject faults at the rates of `faults` from now on.
    pub const fn set_faults(&mut self, faults: DiskFaults) {
        self.faults = faults;
    }

    /// The faults injected so far, by kind.
    #[must_use]
    pub const fn counters(&self) -> DiskFaultCounters {
        self.counters
    }

    /// How many changes to files, writes among them, became durable for
    /// want of room in the list of unsynced ones: since then, a power loss
    /// can no longer undo them. Counted in every build. An exploration that
    /// finds it above 0 has left out runs in which they were lost.
    #[must_use]
    pub const fn forced_writes(&self) -> u64 {
        self.forced_writes
    }

    /// How many changes to directories were settled for want of room in
    /// the list of unsynced ones: made durable, or, where none could be
    /// made durable before a change it depends on, dropped from the list
    /// so that a power loss surely loses it. Counted in every build.
    #[must_use]
    pub const fn forced_dir_changes(&self) -> u64 {
        self.forced_dir_changes
    }

    /// How many writes the disk put elsewhere in their file and reported
    /// done, by a placed [`PlacedFault::MisdirectedWrite`](crate::PlacedFault::MisdirectedWrite)
    /// or by rate.
    #[must_use]
    pub const fn misdirected_writes(&self) -> u64 {
        self.misdirected_writes.count()
    }

    /// Where misdirected write `n` (from 0) landed in its file, and how
    /// many bytes, while it is among the last eight.
    #[must_use]
    pub fn misdirected_write(&self, n: u64) -> Option<(u64, u64)> {
        self.misdirected_writes.get(n)
    }

    /// How many reads the disk took from elsewhere in their file and
    /// reported done, by a placed [`PlacedFault::MisdirectedRead`](crate::PlacedFault::MisdirectedRead).
    #[must_use]
    pub const fn misdirected_reads(&self) -> u64 {
        self.misdirected_reads.count()
    }

    /// Where misdirected read `n` (from 0) read from in its file, and how
    /// many bytes, while it is among the last eight.
    #[must_use]
    pub fn misdirected_read(&self, n: u64) -> Option<(u64, u64)> {
        self.misdirected_reads.get(n)
    }
}
