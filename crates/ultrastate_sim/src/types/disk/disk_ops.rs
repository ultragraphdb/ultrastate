// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Read, sync, reserve and punch.

use super::disk_faults::{misdirect_slot_count, pick_misdirected_off};
use super::log_kind::LogKind;
use super::Disk;
use crate::{Chooser, DiskError, Fault, Kind, PlacedFault};

impl Disk {
    /// Read the file open under `handle` at `at` into `into`, as operation
    /// `op`, and say how many bytes were read: as many as fit, up to the
    /// file's end.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`] for a handle without a file open for
    /// reading; [`DiskError::IsDirectory`]; [`DiskError::Io`] for a bad
    /// sector, a read error drawn, or a placed fault, after the bytes were
    /// read if it is [`PlacedFault::FailAfter`].
    pub fn read(
        &mut self,
        handle: u32,
        at: u64,
        into: &mut [u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        let placed = self.take_placed(op);
        let open = self.open_file(handle)?;
        let ii = open.inode as usize;
        if self.inodes[ii].is_dir {
            return Err(DiskError::IsDirectory);
        }
        if !open.flags.read() && open.flags.write() {
            return Err(DiskError::BadHandle);
        }
        let live = self.live_size(ii);
        let n = if at >= live {
            0
        } else {
            into.len().min((live - at) as usize)
        };
        let dst = &mut into[..n];
        match placed {
            Some(PlacedFault::FailAfter) => {
                self.read_overlay(ii, dst, at);
                self.counters.placed_fail_after.one();
                return Err(DiskError::Io);
            }
            Some(PlacedFault::MisdirectedRead) => {
                return Ok(self.read_elsewhere(ii, dst, at, chooser));
            }
            Some(_) => {
                self.counters.placed_fail.one();
                return Err(DiskError::Io);
            }
            None => {}
        }
        if n == 0 {
            return Ok(0);
        }
        let s = u64::from(self.sector_size);
        let first_sec = at / s;
        let last_sec = (at + n as u64 - 1) / s;
        let ino_num = self.inodes[ii].ino;
        if self.has_read_error(ino_num, first_sec, last_sec) {
            return Err(DiskError::Io);
        }
        if chooser.chance(Fault::READ_ERROR, self.faults.read_error()) {
            let sec = first_sec + chooser.below(Kind::Size, last_sec - first_sec + 1);
            self.record_read_error(ino_num, sec);
            self.counters.read_error.one();
            return Err(DiskError::Io);
        }
        self.read_overlay(ii, dst, at);
        if chooser.chance(Fault::BIT_FLIP, self.faults.bit_flip()) {
            let byte = chooser.below(Kind::Size, n as u64) as usize;
            dst[byte] ^= 1u8 << chooser.below(Kind::Size, 8);
            self.counters.bit_flip.one();
        }
        Ok(n)
    }

    /// A read the disk takes from another place of the file, whole sectors
    /// away, and reports done; where it read from is noted. With no other
    /// place the read fits in, it reads its own bytes.
    fn read_elsewhere(
        &mut self,
        ii: usize,
        dst: &mut [u8],
        at: u64,
        chooser: &mut Chooser,
    ) -> usize {
        let n = dst.len();
        if n == 0 {
            return 0;
        }
        let s = u64::from(self.sector_size);
        let (other, ov_start, ov_count) = misdirect_slot_count(self.live_size(ii), at, n, s);
        if other > 0 {
            let from = pick_misdirected_off(chooser, other, ov_start, ov_count, s);
            self.read_overlay(ii, dst, from);
            self.misdirected_reads.note(from, n as u64);
            self.counters.misdirected_read.one();
        } else {
            self.read_overlay(ii, dst, at);
        }
        n
    }

    /// Sync the file or directory open under `handle`, as operation `op`:
    /// a file's writes become durable, a directory's changes to names
    /// where nothing earlier keeps them back.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`]; [`DiskError::Io`] for a sync that fails,
    /// by rate or by a placed fault: what it would have covered stays
    /// readable, and never becomes durable, though a later sync succeeds.
    /// A placed [`PlacedFault::FailAfter`] syncs, and then fails.
    pub fn sync(&mut self, handle: u32, op: u64, chooser: &mut Chooser) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        let ii = self.open_file(handle)?.inode as usize;
        match placed {
            Some(PlacedFault::FailAfter) => {
                self.sync_inode(ii);
                self.counters.placed_fail_after.one();
                return Err(DiskError::Io);
            }
            Some(_) => {
                self.poison_inode(ii);
                self.counters.placed_fail.one();
                return Err(DiskError::Io);
            }
            None => {}
        }
        if chooser.chance(Fault::SYNC_FAIL, self.faults.sync_fail()) {
            self.poison_inode(ii);
            self.counters.sync_fail.one();
            return Err(DiskError::Io);
        }
        self.sync_inode(ii);
        Ok(())
    }

    fn sync_inode(&mut self, ii: usize) {
        if self.inodes[ii].is_dir {
            self.sync_dir(ii);
        } else {
            self.sync_file(ii);
        }
    }

    fn poison_inode(&mut self, ii: usize) {
        if self.inodes[ii].is_dir {
            self.poison_dir(ii);
        } else {
            self.poison_file(ii);
        }
    }

    /// Reserve `len` bytes at `at` of the file open under `handle`, as
    /// operation `op`, as `fallocate(2)`: unless `keep_size`, the file
    /// grows to cover them, as an unsynced change.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`] for a handle without a file open for
    /// writing; [`DiskError::IsDirectory`]; [`DiskError::Invalid`] for a
    /// length of 0; [`DiskError::NoSpace`] past
    /// [`DiskConfig::max_bytes_per_file`](crate::DiskConfig::max_bytes_per_file)
    /// or for a refusal drawn; [`DiskError::Io`] for a placed fault, after
    /// the reservation if it is [`PlacedFault::FailAfter`].
    pub fn reserve(
        &mut self,
        handle: u32,
        at: u64,
        len: u64,
        keep_size: bool,
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        let ii = self.writable(handle, len)?;
        let end = at.checked_add(len).ok_or(DiskError::NoSpace)?;
        if end > self.max_bytes_per_file as u64 {
            return Err(DiskError::NoSpace);
        }
        let grows = !keep_size;
        match placed {
            Some(PlacedFault::FailAfter) => {
                self.extend(ii, end, grows);
                self.counters.placed_fail_after.one();
                return Err(DiskError::Io);
            }
            Some(_) => {
                self.counters.placed_fail.one();
                return Err(DiskError::Io);
            }
            None => {}
        }
        if chooser.chance(Fault::RESERVE_REFUSED, self.faults.reserve_refused()) {
            self.counters.reserve_refused.one();
            return Err(DiskError::NoSpace);
        }
        self.extend(ii, end, grows);
        Ok(())
    }

    /// Punch a hole of `len` bytes at `at` into the file open under
    /// `handle`, as operation `op`: the bytes read as zeros, as an unsynced
    /// change, and the bad sectors wholly inside are repaired.
    ///
    /// # Errors
    ///
    /// As [`reserve`](Self::reserve), with [`DiskError::NotSupported`] for
    /// a refusal drawn.
    pub fn punch(
        &mut self,
        handle: u32,
        at: u64,
        len: u64,
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        let ii = self.writable(handle, len)?;
        match placed {
            Some(PlacedFault::FailAfter) => {
                self.apply_punch(ii, at, len);
                self.counters.placed_fail_after.one();
                return Err(DiskError::Io);
            }
            Some(_) => {
                self.counters.placed_fail.one();
                return Err(DiskError::Io);
            }
            None => {}
        }
        if chooser.chance(Fault::PUNCH_REFUSED, self.faults.punch_refused()) {
            self.counters.punch_refused.one();
            return Err(DiskError::NotSupported);
        }
        self.apply_punch(ii, at, len);
        Ok(())
    }

    /// The inode of the file open under `handle` for writing, for a change
    /// of `len` bytes.
    fn writable(&self, handle: u32, len: u64) -> Result<usize, DiskError> {
        let open = self.open_file(handle)?;
        let ii = open.inode as usize;
        if self.inodes[ii].is_dir {
            return Err(DiskError::IsDirectory);
        }
        if !open.flags.write() {
            return Err(DiskError::BadHandle);
        }
        if len == 0 {
            return Err(DiskError::Invalid);
        }
        Ok(ii)
    }

    /// Grow inode `ii` to `end`, if `grows` and it is shorter.
    fn extend(&mut self, ii: usize, end: u64, grows: bool) {
        if grows && end > self.live_size(ii) {
            self.push_log_entry(ii, LogKind::Extend { end }, &[]);
        }
    }

    fn apply_punch(&mut self, ii: usize, file_off: u64, len: u64) {
        self.push_log_entry(ii, LogKind::Punch { file_off, len }, &[]);
        let ino_num = self.inodes[ii].ino;
        self.clear_read_errors_range(ino_num, file_off, file_off.saturating_add(len));
    }
}
