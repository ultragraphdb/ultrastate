// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The list of unsynced changes to directories: recorded, synced,
//! poisoned by a failed sync, and settled by a power loss.

use super::apply_reclaim::ApplyReclaim;
use super::dir_change::DirChange;
use super::dir_change_kind::DirChangeKind;
use super::Disk;
use crate::{Chooser, Kind};
use core::ops::Range;

impl Disk {
    /// Record `kind`, whose last parts of names lie in scratch A at
    /// `a_range` and in scratch B at `b_range`. With the list full, one
    /// change is settled first, and counted.
    pub(super) fn record_dir_change(
        &mut self,
        kind: DirChangeKind,
        a_range: Range<usize>,
        b_range: Range<usize>,
    ) {
        if self.dir_log_len >= self.dir_log.len() {
            self.evict_one_dir_change();
            self.forced_dir_changes += 1;
        }
        // The arena has a slot for each entry of the list, and the list
        // has room now.
        let slot = self
            .dir_arena_used
            .iter()
            .position(|&u| !u)
            .unwrap_or_default();
        self.dir_arena_used[slot] = true;
        let base = slot * 2 * self.max_name_len;
        let a_len = a_range.len();
        self.dir_name_arena[base..base + a_len].copy_from_slice(&self.scratch_a[a_range]);
        let b_len = b_range.len();
        if b_len > 0 {
            let b_off = base + self.max_name_len;
            self.dir_name_arena[b_off..b_off + b_len].copy_from_slice(&self.scratch_b[b_range]);
        }
        for r in kind.refs().into_iter().flatten() {
            self.inodes[r as usize].dir_log_refs += 1;
        }
        let cross_dir = matches!(
            kind,
            DirChangeKind::Rename {
                old_parent,
                new_parent,
                ..
            } if old_parent != new_parent
        );
        self.dir_log[self.dir_log_len] = DirChange {
            kind,
            arena_slot: slot as u32,
            old_dir_synced: false,
            new_dir_synced: !cross_dir,
            poisoned: false,
        };
        self.dir_log_len += 1;
    }

    /// Settle the oldest change that can be made durable before every
    /// change it depends on; with none, drop the oldest, which a power
    /// loss then surely loses.
    fn evict_one_dir_change(&mut self) {
        if let Some(idx) = (0..self.dir_log_len).find(|&i| {
            !self.dir_log[i].poisoned
                && !self.dir_entry_blocked_by_earlier(i)
                && self.dir_parents_durable(self.dir_log[i].kind)
        }) {
            let refs = self.dir_log[idx].kind.refs();
            let reclaim = self.apply_dir_change_to_durable(idx);
            self.remove_dir_entry(idx);
            self.reclaim_dir_inodes(refs, reclaim);
        } else {
            let refs = self.dir_log[0].kind.refs();
            self.remove_dir_entry(0);
            for r in refs.into_iter().flatten() {
                self.free_inode_if_dead(r as usize);
            }
        }
    }

    /// Whether every directory `kind` changes is durable itself.
    fn dir_parents_durable(&self, kind: DirChangeKind) -> bool {
        kind.parents()
            .into_iter()
            .flatten()
            .all(|p| self.find_durable_inode(p).is_some())
            && !matches!(kind, DirChangeKind::Empty)
    }

    /// Take change `idx` off the list.
    fn remove_dir_entry(&mut self, idx: usize) {
        let e = self.dir_log[idx];
        for r in e.kind.refs().into_iter().flatten() {
            let ii = r as usize;
            self.inodes[ii].dir_log_refs = self.inodes[ii].dir_log_refs.saturating_sub(1);
        }
        self.dir_arena_used[e.arena_slot as usize] = false;
        self.dir_log.copy_within(idx + 1..self.dir_log_len, idx);
        self.dir_log_len -= 1;
    }

    /// The last parts of the names of change `idx`, each with the
    /// directory that holds it.
    pub(super) fn dir_entry_names(&self, idx: usize) -> [Option<(u32, &[u8])>; 2] {
        let e = self.dir_log[idx];
        let base_off = e.arena_slot as usize * 2 * self.max_name_len;
        let at = |off: usize, len: u16| &self.dir_name_arena[off..off + len as usize];
        match e.kind {
            DirChangeKind::Empty => [None, None],
            DirChangeKind::Create {
                parent, name_len, ..
            }
            | DirChangeKind::Mkdir {
                parent, name_len, ..
            }
            | DirChangeKind::Unlink {
                parent, name_len, ..
            } => [Some((parent, at(base_off, name_len))), None],
            DirChangeKind::Rename {
                old_parent,
                new_parent,
                old_len,
                new_len,
                ..
            } => [
                Some((old_parent, at(base_off, old_len))),
                Some((new_parent, at(base_off + self.max_name_len, new_len))),
            ],
        }
    }

    /// Directory `dir_ii` was synced: each change to it that no failed
    /// sync poisoned is marked, and each change whose directories are all
    /// synced becomes durable, in order, where nothing earlier blocks it.
    pub(super) fn sync_dir(&mut self, dir_ii: usize) {
        let d = dir_ii as u32;
        for entry in &mut self.dir_log[..self.dir_log_len] {
            if entry.poisoned {
                continue;
            }
            match entry.kind {
                DirChangeKind::Create { parent, .. }
                | DirChangeKind::Mkdir { parent, .. }
                | DirChangeKind::Unlink { parent, .. }
                    if parent == d =>
                {
                    entry.old_dir_synced = true;
                }
                DirChangeKind::Rename {
                    old_parent,
                    new_parent,
                    ..
                } => {
                    entry.old_dir_synced |= old_parent == d;
                    entry.new_dir_synced |= new_parent == d;
                }
                DirChangeKind::Empty
                | DirChangeKind::Create { .. }
                | DirChangeKind::Mkdir { .. }
                | DirChangeKind::Unlink { .. } => {}
            }
        }
        let mut i = 0;
        while i < self.dir_log_len {
            let e = self.dir_log[i];
            if !e.poisoned
                && e.old_dir_synced
                && e.new_dir_synced
                && !self.dir_entry_blocked_by_earlier(i)
                && self.dir_parents_durable(e.kind)
            {
                let refs = e.kind.refs();
                let reclaim = self.apply_dir_change_to_durable(i);
                self.remove_dir_entry(i);
                self.reclaim_dir_inodes(refs, reclaim);
            } else {
                i += 1;
            }
        }
    }

    /// A sync of directory `dir_ii` failed: each change to it not yet
    /// synced is poisoned, and never becomes durable.
    pub(super) fn poison_dir(&mut self, dir_ii: usize) {
        let d = dir_ii as u32;
        for entry in &mut self.dir_log[..self.dir_log_len] {
            let hit = match entry.kind {
                DirChangeKind::Create { parent, .. }
                | DirChangeKind::Mkdir { parent, .. }
                | DirChangeKind::Unlink { parent, .. } => parent == d && !entry.old_dir_synced,
                DirChangeKind::Rename {
                    old_parent,
                    new_parent,
                    ..
                } => {
                    (old_parent == d && !entry.old_dir_synced)
                        || (new_parent == d && !entry.new_dir_synced)
                }
                DirChangeKind::Empty => false,
            };
            entry.poisoned |= hit;
        }
    }

    /// The power is lost: each change neither poisoned nor synced is kept
    /// or lost as the chooser says, each synced one kept.
    pub(super) fn settle_dir_log(&mut self, chooser: &mut Chooser) {
        for i in 0..self.dir_log_len {
            let e = self.dir_log[i];
            if e.poisoned {
                continue;
            }
            let keep = (e.old_dir_synced && e.new_dir_synced) || chooser.below(Kind::Pick, 2) == 1;
            if keep {
                let _: ApplyReclaim = self.apply_dir_change_to_durable(i);
            }
        }
        self.dir_log_len = 0;
        self.dir_arena_used.fill(false);
        for ino in &mut self.inodes {
            ino.dir_log_refs = 0;
        }
    }
}
