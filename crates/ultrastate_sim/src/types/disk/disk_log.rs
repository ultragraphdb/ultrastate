// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The list of unsynced changes to files: kept, made durable when full or
//! synced, and folded aside by a failed sync.

use super::log_entry::LogEntry;
use super::log_kind::LogKind;
use super::Disk;
use crate::{Chooser, DiskError, Fault};

impl Disk {
    /// The bytes a read of inode `ii` can reach: what is durable, or what a
    /// failed sync left readable, with the unsynced changes on top.
    pub(super) fn live_size(&self, ii: usize) -> u64 {
        let di = self.inodes[ii].data_idx as usize;
        let mut sz = self.poisoned_eof[di].unwrap_or(self.inodes[ii].durable_size);
        for entry in &self.log_entries[..self.log_len] {
            if entry.inode as usize != ii {
                continue;
            }
            match entry.kind {
                LogKind::Write { file_off, len, .. } => {
                    sz = sz.max(file_off + u64::from(len));
                }
                LogKind::Truncate => sz = 0,
                LogKind::Extend { end } => sz = sz.max(end),
                LogKind::Punch { .. } | LogKind::Empty => {}
            }
        }
        sz
    }

    /// Keep a write of `bytes` to inode `ii` at `file_off` unsynced.
    pub(super) fn push_write_log(&mut self, ii: usize, file_off: u64, bytes: &[u8]) {
        self.push_log_entry(
            ii,
            LogKind::Write {
                file_off,
                len: bytes.len() as u32,
                buf_off: 0,
            },
            bytes,
        );
    }

    /// Keep `kind`, a change to inode `ii` with `bytes`, unsynced. With the
    /// list full, its oldest entries become durable first; a change larger
    /// than the whole list becomes durable at once, after the earlier
    /// changes to its file. Each is counted.
    pub(super) fn push_log_entry(&mut self, ii: usize, kind: LogKind, bytes: &[u8]) {
        let need = bytes.len();
        let cap_bytes = self.log_bytes.len();
        if self.max_log_entries == 0 || need > cap_bytes {
            let before = self.log_len;
            self.flush_clean_entries_for_inode(ii);
            self.forced_writes += (before - self.log_len) as u64 + 1;
            self.apply_direct_to_durable(ii, kind, bytes);
            return;
        }
        while self.log_len >= self.max_log_entries || self.log_bytes_used + need > cap_bytes {
            self.evict_log_entry(0);
            self.forced_writes += 1;
        }
        let buf_off = if need > 0 {
            if self.log_arena_tail + need > cap_bytes {
                self.compact_log_bytes();
            }
            let off = self.log_arena_tail;
            self.log_bytes[off..off + need].copy_from_slice(bytes);
            self.log_arena_tail += need;
            self.log_bytes_used += need;
            off
        } else {
            0
        };
        let stored_kind = match kind {
            LogKind::Write { file_off, len, .. } => LogKind::Write {
                file_off,
                len,
                buf_off,
            },
            other @ (LogKind::Empty
            | LogKind::Punch { .. }
            | LogKind::Truncate
            | LogKind::Extend { .. }) => other,
        };
        self.log_entries[self.log_len] = LogEntry {
            inode: ii as u32,
            kind: stored_kind,
        };
        self.log_len += 1;
    }

    /// Make every unsynced change to inode `ii` durable, in order.
    pub(super) fn flush_clean_entries_for_inode(&mut self, ii: usize) {
        let mut i = 0;
        while i < self.log_len {
            if self.log_entries[i].inode as usize == ii {
                self.evict_log_entry(i);
            } else {
                i += 1;
            }
        }
    }

    /// Make entry `idx` durable and take it off the list.
    fn evict_log_entry(&mut self, idx: usize) {
        let entry = self.log_entries[idx];
        let ii = entry.inode as usize;
        self.apply_kind_to_durable(ii, entry.kind);
        self.remove_log_entry(idx);
    }

    /// Make `kind`, with `bytes` for a write, durable without the list.
    fn apply_direct_to_durable(&mut self, ii: usize, kind: LogKind, bytes: &[u8]) {
        match kind {
            LogKind::Write { file_off, .. } => {
                self.write_bytes_to_durable(ii, file_off, bytes);
            }
            other @ (LogKind::Empty
            | LogKind::Punch { .. }
            | LogKind::Truncate
            | LogKind::Extend { .. }) => self.apply_kind_to_durable(ii, other),
        }
    }

    /// Take entry `idx` off the list.
    pub(super) fn remove_log_entry(&mut self, idx: usize) {
        let b = self.log_entries[idx].byte_len();
        self.log_bytes_used = self.log_bytes_used.saturating_sub(b);
        self.log_entries.copy_within(idx + 1..self.log_len, idx);
        self.log_len -= 1;
    }

    /// Move the bytes of the writes on the list to the front of the arena.
    fn compact_log_bytes(&mut self) {
        let mut cursor = 0usize;
        for entry in &mut self.log_entries[..self.log_len] {
            if let LogKind::Write { len, buf_off, .. } = &mut entry.kind {
                let n = *len as usize;
                if *buf_off != cursor {
                    self.log_bytes.copy_within(*buf_off..*buf_off + n, cursor);
                    *buf_off = cursor;
                }
                cursor += n;
            }
        }
        self.log_arena_tail = cursor;
        self.log_bytes_used = cursor;
    }

    /// Write `bytes` durably to inode `ii` at `file_off`, zeroing a gap.
    fn write_bytes_to_durable(&mut self, ii: usize, file_off: u64, bytes: &[u8]) {
        let di = self.inodes[ii].data_idx as usize;
        self.stale(di);
        let d_base = di * self.max_bytes_per_file;
        let old_sz = self.inodes[ii].durable_size;
        if !bytes.is_empty() && file_off > old_sz {
            self.durable_data[d_base + old_sz as usize..d_base + file_off as usize].fill(0);
        }
        let dst = d_base + file_off as usize;
        self.durable_data[dst..dst + bytes.len()].copy_from_slice(bytes);
        let end = file_off + bytes.len() as u64;
        if end > old_sz {
            self.inodes[ii].durable_size = end;
        }
        if !bytes.is_empty() {
            self.clear_poisoned_range(di, file_off as usize, end as usize);
            if let Some(pe) = self.poisoned_eof[di] {
                self.poisoned_eof[di] = Some(pe.max(end));
            }
        }
    }

    /// Make `kind`, whose bytes for a write lie in the arena, durable.
    pub(super) fn apply_kind_to_durable(&mut self, ii: usize, kind: LogKind) {
        let di = self.inodes[ii].data_idx as usize;
        self.stale(di);
        let d_base = di * self.max_bytes_per_file;
        match kind {
            LogKind::Write {
                file_off,
                len,
                buf_off,
            } => {
                let n = len as usize;
                let old_sz = self.inodes[ii].durable_size;
                if n > 0 && file_off > old_sz {
                    self.durable_data[d_base + old_sz as usize..d_base + file_off as usize].fill(0);
                }
                let dst = d_base + file_off as usize;
                self.durable_data[dst..dst + n]
                    .copy_from_slice(&self.log_bytes[buf_off..buf_off + n]);
                let end = file_off + n as u64;
                if end > old_sz {
                    self.inodes[ii].durable_size = end;
                }
                if n > 0 {
                    self.clear_poisoned_range(di, file_off as usize, end as usize);
                    if let Some(pe) = self.poisoned_eof[di] {
                        self.poisoned_eof[di] = Some(pe.max(end));
                    }
                }
            }
            LogKind::Punch { file_off, len } => {
                let sz = self.inodes[ii].durable_size;
                let s = file_off.min(sz) as usize;
                let e = file_off.saturating_add(len).min(sz) as usize;
                if e > s {
                    self.durable_data[d_base + s..d_base + e].fill(0);
                }
                let p_end = file_off
                    .saturating_add(len)
                    .min(self.max_bytes_per_file as u64) as usize;
                let p_start = file_off.min(p_end as u64) as usize;
                self.clear_poisoned_range(di, p_start, p_end);
            }
            LogKind::Truncate => {
                let sz = self.inodes[ii].durable_size as usize;
                if sz > 0 {
                    self.durable_data[d_base..d_base + sz].fill(0);
                }
                self.inodes[ii].durable_size = 0;
                self.clear_poisoned_inode(di);
            }
            LogKind::Extend { end } => {
                let sz = self.inodes[ii].durable_size;
                if end > sz {
                    self.durable_data[d_base + sz as usize..d_base + end as usize].fill(0);
                    self.inodes[ii].durable_size = end;
                }
                if let Some(pe) = self.poisoned_eof[di] {
                    self.poisoned_eof[di] = Some(pe.max(end));
                }
            }
            LogKind::Empty => {}
        }
    }

    /// A sync of file `ii` succeeded.
    pub(super) fn sync_file(&mut self, ii: usize) {
        self.flush_clean_entries_for_inode(ii);
    }

    /// End a write of `written` bytes to file `ii`, opened for durable
    /// writes: what the file has unsynced becomes durable before the write
    /// returns, as a sync after it would. The sync can fail as any other
    /// does.
    pub(super) fn settle_durable_write(
        &mut self,
        ii: usize,
        written: usize,
        chooser: &mut Chooser,
    ) -> Result<usize, DiskError> {
        if chooser.chance(Fault::SYNC_FAIL, self.faults.sync_fail()) {
            self.poison_file(ii);
            self.counters.sync_fail.one();
            return Err(DiskError::Io);
        }
        self.sync_file(ii);
        Ok(written)
    }

    /// A sync of file `ii` failed: its unsynced changes leave the list,
    /// stay readable in the poisoned overlay, and never become durable.
    pub(super) fn poison_file(&mut self, ii: usize) {
        let di = self.inodes[ii].data_idx as usize;
        self.stale(di);
        let mut i = 0;
        while i < self.log_len {
            let entry = self.log_entries[i];
            if entry.inode as usize == ii {
                self.fold_entry_to_poisoned(di, ii, entry.kind);
                self.remove_log_entry(i);
            } else {
                i += 1;
            }
        }
    }

    /// Drop every unsynced change to inode `ii`, which is gone.
    pub(super) fn purge_inode_log(&mut self, ii: usize) {
        let mut i = 0;
        while i < self.log_len {
            if self.log_entries[i].inode as usize == ii {
                self.remove_log_entry(i);
            } else {
                i += 1;
            }
        }
    }
}
