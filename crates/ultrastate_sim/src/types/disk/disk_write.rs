// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Writes, of one buffer or of several pieces: either is one write, which
//! meets one fault, placed or drawn, and is synced once for a file opened
//! for durable writes.

use super::disk_faults::{misdirect_slot_count, pick_misdirected_off, sector_cut_bounds};
use super::Disk;
use crate::{Chooser, DiskError, Fault, Gather, PlacedFault};

/// How many bytes the pieces of `data` hold.
pub(super) fn total<G: Gather + ?Sized>(data: &G) -> usize {
    (0..data.pieces()).map(|i| data.piece(i).len()).sum()
}

/// Write the first `n` bytes of `data` to inode `ii` from `file_off` on,
/// unsynced.
pub(super) fn commit<G: Gather + ?Sized>(
    disk: &mut Disk,
    ii: usize,
    file_off: u64,
    n: usize,
    data: &G,
) {
    let (mut to, mut left) = (file_off, n);
    for i in 0..data.pieces() {
        if left == 0 {
            return;
        }
        let piece = data.piece(i);
        let take = piece.len().min(left);
        disk.commit_write(ii, to, &piece[..take]);
        (to, left) = (to + take as u64, left - take);
    }
}

impl Disk {
    /// Write `bytes` to the file open under `handle` at `at`, as operation
    /// `op`, and say how many were written. The bytes are readable at once
    /// and durable after a sync, or at once for a file opened for durable
    /// writes.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`] for a handle without a file open for
    /// writing; [`DiskError::IsDirectory`]; [`DiskError::NoSpace`] past
    /// [`DiskConfig::max_bytes_per_file`](crate::DiskConfig::max_bytes_per_file);
    /// [`DiskError::Io`] for a fault that is reported, and for a failed
    /// sync of a durable write.
    pub fn write(
        &mut self,
        handle: u32,
        at: u64,
        bytes: &[u8],
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        self.write_gather(handle, at, &[bytes], op, chooser)
    }

    /// Write the pieces of `data`, one after the other, as one write, as
    /// [`write`](Self::write) does: as `pwritev(2)`.
    ///
    /// # Errors
    ///
    /// As [`write`](Self::write).
    pub fn write_gather<G: Gather + ?Sized>(
        &mut self,
        handle: u32,
        at: u64,
        data: &G,
        op: u64,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        let placed = self.take_placed(op);
        let open = self.open_file(handle)?;
        let ii = open.inode as usize;
        if self.inodes[ii].is_dir {
            return Err(DiskError::IsDirectory);
        }
        if !open.flags.write() {
            return Err(DiskError::BadHandle);
        }
        let end = at
            .checked_add(total(data) as u64)
            .ok_or(DiskError::NoSpace)?;
        if end > self.max_bytes_per_file as u64 {
            return Err(DiskError::NoSpace);
        }
        let res = match placed {
            Some(fault) => self.write_placed(ii, at, data, fault, chooser),
            None => self.write_rolled(ii, at, data, chooser),
        };
        match res {
            Ok(n) if open.flags.durable() && n > 0 => self.settle_durable_write(ii, n, chooser),
            other => other,
        }
    }

    /// A write with no placed fault: each rate is drawn in turn.
    fn write_rolled<G: Gather + ?Sized>(
        &mut self,
        ii: usize,
        file_off: u64,
        data: &G,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        let len = total(data);
        if len == 0 {
            return Ok(0);
        }
        let s = u64::from(self.sector_size);
        let f = self.faults;
        if chooser.chance(Fault::LOST_REPORTED, f.lost_reported()) {
            self.counters.lost_reported.one();
            return Err(DiskError::Io);
        }
        if chooser.chance(Fault::LOST_SILENT, f.lost_silent()) {
            self.counters.lost_silent.one();
            return Ok(len);
        }
        let cuts = sector_cut_bounds(file_off, len, s);
        if cuts.is_some() && chooser.chance(Fault::SHORT_WRITE, f.short_write()) {
            return Ok(self.inject_short_write(ii, file_off, data, chooser));
        }
        if chooser.chance(Fault::TORN_REPORTED, f.torn_reported()) {
            return self.inject_torn_write(ii, file_off, data, true, chooser);
        }
        if chooser.chance(Fault::TORN_SILENT, f.torn_silent()) {
            return self.inject_torn_write(ii, file_off, data, false, chooser);
        }
        let live = self.live_size(ii);
        let (other, ov_start, ov_count) = misdirect_slot_count(live, file_off, len, s);
        if other > 0 && chooser.chance(Fault::MISDIRECTED, f.misdirected_write()) {
            self.write_elsewhere(ii, data, (other, ov_start, ov_count), chooser);
            return Ok(len);
        }
        commit(self, ii, file_off, len, data);
        Ok(len)
    }

    /// A write that meets the fault placed on it.
    fn write_placed<G: Gather + ?Sized>(
        &mut self,
        ii: usize,
        file_off: u64,
        data: &G,
        fault: PlacedFault,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        let len = total(data);
        let s = u64::from(self.sector_size);
        match fault {
            PlacedFault::Fail | PlacedFault::MisdirectedRead => {
                self.counters.placed_fail.one();
                Err(DiskError::Io)
            }
            PlacedFault::FailAfter => {
                commit(self, ii, file_off, len, data);
                self.counters.placed_fail_after.one();
                Err(DiskError::Io)
            }
            PlacedFault::LostReported => {
                self.counters.lost_reported.one();
                Err(DiskError::Io)
            }
            PlacedFault::LostSilent => {
                self.counters.lost_silent.one();
                Ok(len)
            }
            PlacedFault::ShortWrite => {
                if sector_cut_bounds(file_off, len, s).is_some() {
                    Ok(self.inject_short_write(ii, file_off, data, chooser))
                } else {
                    commit(self, ii, file_off, len, data);
                    Ok(len)
                }
            }
            PlacedFault::TornReported => self.inject_torn_write(ii, file_off, data, true, chooser),
            PlacedFault::TornSilent => self.inject_torn_write(ii, file_off, data, false, chooser),
            PlacedFault::MisdirectedWrite => {
                let live = self.live_size(ii);
                let slots = misdirect_slot_count(live, file_off, len, s);
                if slots.0 > 0 {
                    self.write_elsewhere(ii, data, slots, chooser);
                } else {
                    commit(self, ii, file_off, len, data);
                }
                Ok(len)
            }
        }
    }

    /// Write all of `data` to a place of inode `ii` the chooser picks among
    /// those `slots` counts, and note where.
    fn write_elsewhere<G: Gather + ?Sized>(
        &mut self,
        ii: usize,
        data: &G,
        slots: (u64, u64, u64),
        chooser: &mut Chooser,
    ) {
        let len = total(data);
        let (other, ov_start, ov_count) = slots;
        let s = u64::from(self.sector_size);
        let dst = pick_misdirected_off(chooser, other, ov_start, ov_count, s);
        commit(self, ii, dst, len, data);
        self.misdirected_writes.note(dst, len as u64);
        self.counters.misdirected_write.one();
    }

    /// Keep `data`, written to inode `ii` at `file_off`, unsynced; the bad
    /// sectors it covers are repaired.
    pub(super) fn commit_write(&mut self, ii: usize, file_off: u64, data: &[u8]) {
        if !data.is_empty() {
            self.push_write_log(ii, file_off, data);
            let ino_num = self.inodes[ii].ino;
            self.clear_read_errors_range(ino_num, file_off, file_off + data.len() as u64);
        }
    }
}
