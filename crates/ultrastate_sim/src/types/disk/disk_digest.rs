// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! What of the disk goes into a digest.
//!
//! The disk allocates all of its room when it is built, and a digest is
//! taken at every quiet point of every replay, so only what can change what
//! the disk does next goes in: each used file's bytes up to the size a read
//! can reach (a file that grows has its gap zeroed first, a slot is zeroed
//! when it is taken, and a read past that size reads zeros), the bytes of a
//! failed sync's overlay where its mask is set, names up to their lengths,
//! the unsynced changes and the bytes they hold, the bad sectors, the rates
//! and the placed faults. The counts, the notes of misdirections, the
//! scratch buffers, filled before every use, and the fixed sizes are left
//! out.
//!
//! A file's bytes go in as their own digest, kept beside its data slot
//! until a write, a failed sync, a flipped bit or a power loss changes the
//! slot: most quiet points change no file. With
//! [`DiskConfig::check_digests`](crate::DiskConfig::check_digests) set,
//! every kept digest is computed again and must match, so a change that
//! forgot to drop it is found at once.

use super::Disk;
use crate::{Digest, Digester};
use std::hash::Hasher;

/// The bytes [`sparse`] digests at a time.
const PIECE: usize = 4096;

/// Add `bytes[from..to]` to `d` in pieces of [`PIECE`] bytes: each its
/// offset and, unless it is all zeros, its own digest; then an end that no
/// offset can be, and `to`.
fn sparse(d: &mut Digester, bytes: &[u8], from: usize, to: usize) {
    let mut at = from;
    while at < to {
        let end = (at + PIECE).min(to);
        let piece = &bytes[at..end];
        d.write_usize(at);
        if piece.iter().any(|&b| b != 0) {
            let mut f = Digester::new();
            f.write(piece);
            d.write_u128(f.digest());
        }
        at = end;
    }
    d.write_u64(u64::MAX);
    d.write_usize(to);
}

impl Digest for Disk {
    fn digest(&self, d: &mut Digester) {
        let Self {
            // Fixed when the disk is built.
            config: _,
            faults,
            placed,
            placed_len,
            // Counts for tests: the disk never reads them.
            counters: _,
            forced_writes: _,
            forced_dir_changes: _,
            max_bytes_per_file,
            mask_stride: _,
            max_name_len: _,
            sector_size: _,
            max_log_entries: _,
            inodes,
            data_used,
            // The files' bytes, by `file`.
            durable_data: _,
            poisoned_data: _,
            poisoned_mask: _,
            poisoned_eof,
            file_digest: _,
            names,
            name_bytes,
            durable_names,
            durable_name_bytes,
            open_slots,
            log_entries,
            log_len,
            log_bytes,
            log_bytes_used,
            log_arena_tail,
            dir_log,
            dir_log_len,
            dir_arena_used,
            dir_name_arena,
            read_errors,
            // Only say what was done: the bytes they left are the files'.
            misdirected_writes: _,
            misdirected_reads: _,
            // Filled before every use.
            scratch_a: _,
            scratch_b: _,
            durable_scratch_a: _,
            durable_scratch_b: _,
            next_ino,
        } = self;
        d.add(faults);
        d.add(&placed[..*placed_len]);
        d.add(inodes);
        d.add(data_used);
        d.add(poisoned_eof);
        self.files(d, *max_bytes_per_file);
        d.add(names);
        sparse(d, name_bytes, 0, name_bytes.len());
        d.add(durable_names);
        sparse(d, durable_name_bytes, 0, durable_name_bytes.len());
        d.add(open_slots);
        let live = &log_entries[..*log_len];
        d.add(live);
        for e in live {
            if let super::log_kind::LogKind::Write { len, buf_off, .. } = e.kind {
                d.add(&log_bytes[buf_off..buf_off + len as usize]);
            }
        }
        d.add(log_bytes_used);
        d.add(log_arena_tail);
        d.add(&dir_log[..*dir_log_len]);
        d.add(dir_arena_used);
        sparse(d, dir_name_arena, 0, dir_name_arena.len());
        d.add(read_errors);
        d.add(next_ino);
    }
}

impl Disk {
    /// Each used file's data slot and the digest of its bytes, up to the
    /// size a read can reach, at most `max`.
    fn files(&self, d: &mut Digester, max: usize) {
        for inode in self.inodes.iter().filter(|i| i.used && !i.is_dir) {
            let slot = inode.data_idx as usize;
            let poisoned = self.poisoned_eof[slot].unwrap_or(0);
            let reach = (inode.durable_size.max(poisoned) as usize).min(max);
            d.add(&slot);
            d.add(&self.file(slot, reach));
        }
    }

    /// Data slot `slot`'s digest, its bytes up to `reach` and its overlay:
    /// the one kept for it while it covers as much, or a new one.
    ///
    /// # Panics
    ///
    /// With [`DiskConfig::check_digests`](crate::DiskConfig::check_digests)
    /// set, if the kept digest differs from a fresh one.
    fn file(&self, slot: usize, reach: usize) -> u128 {
        let (max, stride) = (self.max_bytes_per_file, self.mask_stride);
        let base = slot * max;
        let of_file = || {
            let mut f = Digester::new();
            f.add(&self.durable_data[base..base + reach]);
            let mask = &self.poisoned_mask[slot * stride..(slot + 1) * stride];
            if mask.iter().any(|&m| m != 0) {
                sparse(&mut f, mask, 0, mask.len());
                sparse(&mut f, &self.poisoned_data, base, base + max);
            }
            f.digest()
        };
        let kept = self.file_digest[slot]
            .get()
            .filter(|(r, _)| *r == reach as u64);
        if let Some((_, kept)) = kept {
            assert!(
                !self.config.check_digests() || kept == of_file(),
                "the digest kept for data slot {slot} is stale: a change to it did not drop it"
            );
            return kept;
        }
        let fresh = of_file();
        self.file_digest[slot].set(Some((reach as u64, fresh)));
        fresh
    }

    /// Data slot `di` changed: its kept digest is computed again.
    pub(super) fn stale(&self, di: usize) {
        if let Some(kept) = self.file_digest.get(di) {
            kept.set(None);
        }
    }

    /// Every data slot may have changed.
    pub(super) fn stale_all(&self) {
        for kept in &self.file_digest {
            kept.set(None);
        }
    }
}
