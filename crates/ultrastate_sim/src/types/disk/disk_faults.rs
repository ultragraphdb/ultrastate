// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The arithmetic of sectors for faults, the table of bad sectors, and
//! short and torn writes.

use super::disk_write::{commit, total};
use super::read_error_sector::ReadErrorSector;
use super::Disk;
use crate::{Chooser, DiskError, Gather, Kind};

/// Where a write of `len` bytes at `file_off` can be cut at a sector
/// boundary inside it: the first boundary, and how many there are; none
/// for a write within one sector.
pub(super) fn sector_cut_bounds(file_off: u64, len: usize, sector: u64) -> Option<(u64, u64)> {
    if len == 0 {
        return None;
    }
    let end = file_off.saturating_add(len as u64);
    let first = (file_off / sector + 1) * sector;
    if first >= end {
        return None;
    }
    let last = ((end - 1) / sector) * sector;
    let num_cuts = (last - first) / sector + 1;
    Some((first, num_cuts))
}

/// Of the sector-aligned places a write or read of `len` bytes fits in a
/// file of `live_size` bytes, how many do not overlap the one at
/// `file_off`, and where the overlapping ones start and how many they are.
pub(super) fn misdirect_slot_count(
    live_size: u64,
    file_off: u64,
    len: usize,
    sector: u64,
) -> (u64, u64, u64) {
    if len == 0 || (len as u64) > live_size {
        return (0, 0, 0);
    }
    let len_u = len as u64;
    let max_k = (live_size - len_u) / sector;
    let total = max_k + 1;
    let ov_lo = file_off.saturating_sub(len_u - 1).div_ceil(sector);
    let ov_hi = (file_off + len_u - 1) / sector;
    let ov_start = ov_lo.min(total);
    let ov_end = (ov_hi + 1).min(total);
    let ov_count = ov_end.saturating_sub(ov_start);
    (total - ov_count, ov_start, ov_count)
}

/// The offset of a place the chooser picks among the `other_slots` that do
/// not overlap.
pub(super) fn pick_misdirected_off(
    rng: &mut Chooser,
    other_slots: u64,
    ov_start: u64,
    ov_count: u64,
    sector: u64,
) -> u64 {
    let idx = rng.below(Kind::Pick, other_slots);
    let k = if idx < ov_start { idx } else { idx + ov_count };
    k * sector
}

impl Disk {
    /// Whether a sector of the file with inode number `ino` from
    /// `first_sec` to `last_sec` is bad.
    pub(super) fn has_read_error(&self, ino: u64, first_sec: u64, last_sec: u64) -> bool {
        self.read_errors
            .iter()
            .any(|e| e.used && e.ino == ino && e.sector >= first_sec && e.sector <= last_sec)
    }

    /// Mark `sector` of the file with inode number `ino` bad, if the table
    /// has room.
    pub(super) fn record_read_error(&mut self, ino: u64, sector: u64) {
        if self
            .read_errors
            .iter()
            .any(|e| e.used && e.ino == ino && e.sector == sector)
        {
            return;
        }
        if let Some(slot) = self.read_errors.iter_mut().find(|e| !e.used) {
            *slot = ReadErrorSector {
                used: true,
                ino,
                sector,
            };
        }
    }

    /// Repair the bad sectors of the file with inode number `ino` that lie
    /// wholly in `start..end`.
    pub(super) fn clear_read_errors_range(&mut self, ino: u64, start: u64, end: u64) {
        if end <= start {
            return;
        }
        let s = u64::from(self.sector_size);
        for entry in self.read_errors.iter_mut() {
            if entry.used && entry.ino == ino {
                let sec_start = entry.sector * s;
                let sec_end = sec_start + s;
                if start <= sec_start && sec_end <= end {
                    entry.used = false;
                }
            }
        }
    }

    /// Forget the bad sectors of the file with inode number `ino`.
    pub(super) fn clear_read_errors_for_inode(&mut self, ino: u64) {
        for entry in self.read_errors.iter_mut() {
            if entry.used && entry.ino == ino {
                entry.used = false;
            }
        }
    }

    /// A write cut at a sector boundary the chooser picks, which reports
    /// how much it wrote.
    pub(super) fn inject_short_write<G: Gather + ?Sized>(
        &mut self,
        ii: usize,
        file_off: u64,
        data: &G,
        chooser: &mut Chooser,
    ) -> usize {
        let s = u64::from(self.sector_size);
        let cut_len = match sector_cut_bounds(file_off, total(data), s) {
            Some((first, num_cuts)) => {
                (first + chooser.below(Kind::Size, num_cuts) * s - file_off) as usize
            }
            None => 0,
        };
        if cut_len > 0 {
            commit(self, ii, file_off, cut_len, data);
        }
        self.counters.short_write.one();
        cut_len
    }

    /// A write that leaves a prefix of whole sectors the chooser picks, or
    /// nothing within one sector; it fails if `reported`, and reports the
    /// whole length if not.
    pub(super) fn inject_torn_write<G: Gather + ?Sized>(
        &mut self,
        ii: usize,
        file_off: u64,
        data: &G,
        reported: bool,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        let s = u64::from(self.sector_size);
        if let Some((first, num_cuts)) = sector_cut_bounds(file_off, total(data), s) {
            let cut_len = (first + chooser.below(Kind::Size, num_cuts) * s - file_off) as usize;
            commit(self, ii, file_off, cut_len, data);
        }
        if reported {
            self.counters.torn_reported.one();
            Err(DiskError::Io)
        } else {
            self.counters.torn_silent.one();
            Ok(total(data))
        }
    }
}
