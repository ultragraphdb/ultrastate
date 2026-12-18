// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Calls on names: rename, remove, make a directory, and status.

use super::dir_change_kind::DirChangeKind;
use super::disk_paths::{base_range, normalize_into};
use super::name::Name;
use super::Disk;
use crate::{DiskError, Status};

impl Disk {
    /// Rename `from` to `to`, as operation `op`, replacing a file or an
    /// empty directory there, as `rename(2)`. The new name is durable once
    /// both directories are synced.
    ///
    /// # Errors
    ///
    /// [`DiskError::Busy`] for the root; [`DiskError::NotFound`],
    /// [`DiskError::NotDirectory`], [`DiskError::IsDirectory`],
    /// [`DiskError::NotEmpty`] and [`DiskError::Invalid`] (a directory
    /// moved into itself) as `rename(2)` gives them;
    /// [`DiskError::NameTooLong`] if a name under a moved directory would
    /// grow too long; [`DiskError::Io`] for a placed fault, after the
    /// rename if it is [`PlacedFault::FailAfter`](crate::PlacedFault::FailAfter).
    pub fn rename(&mut self, from: &[u8], to: &[u8], op: u64) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        self.under_placed(placed, |d| d.rename_now(from, to))
    }

    /// Remove the file `path`, as operation `op`, as `unlink(2)`. A file
    /// still open stays until it is closed.
    ///
    /// # Errors
    ///
    /// [`DiskError::NotFound`]; [`DiskError::IsDirectory`] for a
    /// directory; [`DiskError::Io`] for a placed fault, after the removal if
    /// it is [`PlacedFault::FailAfter`](crate::PlacedFault::FailAfter).
    pub fn remove(&mut self, path: &[u8], op: u64) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        self.under_placed(placed, |d| d.remove_now(path))
    }

    /// Make the directory `path`, as operation `op`.
    ///
    /// # Errors
    ///
    /// [`DiskError::Exists`]; [`DiskError::NotFound`] and
    /// [`DiskError::NotDirectory`] for its parent; [`DiskError::NoSpace`]
    /// without a free directory or name; [`DiskError::Io`] for a placed
    /// fault, after the directory was made if it is
    /// [`PlacedFault::FailAfter`](crate::PlacedFault::FailAfter).
    pub fn make_dir(&mut self, path: &[u8], op: u64) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        self.under_placed(placed, |d| d.make_dir_now(path))
    }

    /// What `stat(2)` shows of `path`, as operation `op`.
    ///
    /// # Errors
    ///
    /// [`DiskError::NotFound`]; [`DiskError::Io`] for a placed fault.
    pub fn status(&mut self, path: &[u8], op: u64) -> Result<Status, DiskError> {
        let placed = self.take_placed(op);
        self.under_placed(placed, |d| d.status_now(path))
    }

    fn status_now(&mut self, raw_path: &[u8]) -> Result<Status, DiskError> {
        let len = normalize_into(raw_path, &mut self.scratch_a)?;
        let ni = self
            .find_name(&self.scratch_a[..len])
            .ok_or(DiskError::NotFound)?;
        let ii = self.names[ni].inode as usize;
        let ino = self.inodes[ii];
        let size = if ino.is_dir { 0 } else { self.live_size(ii) };
        Ok(Status::new(ino.is_dir, size, ino.live_links, ino.ino))
    }

    fn rename_now(&mut self, from: &[u8], to: &[u8]) -> Result<(), DiskError> {
        let old_len = normalize_into(from, &mut self.scratch_a)?;
        let new_len = normalize_into(to, &mut self.scratch_b)?;
        let old = &self.scratch_a[..old_len];
        let new = &self.scratch_b[..new_len];
        if old == b"/" || new == b"/" {
            return Err(DiskError::Busy);
        }
        let old_ni = self.find_name(old).ok_or(DiskError::NotFound)?;
        let new_parent_ii = self.check_parent(new)?;
        if old == new {
            return Ok(());
        }
        let old_parent_ii = self.check_parent(old).unwrap_or(0);
        let old_ii = self.names[old_ni].inode as usize;
        let old_is_dir = self.inodes[old_ii].is_dir;
        if old_is_dir && new.len() > old.len() && &new[..old.len()] == old && new[old.len()] == b'/'
        {
            return Err(DiskError::Invalid);
        }
        let dst = self.find_name(new);
        self.check_rename_dst(dst, old_is_dir, new_len)?;
        if old_is_dir && !self.children_fit(old_len, new_len) {
            return Err(DiskError::NameTooLong);
        }
        let mut replaced_ii = None;
        if let Some(dst_ni) = dst {
            let dst_ii = self.names[dst_ni].inode as usize;
            self.names[dst_ni].used = false;
            self.inodes[dst_ii].live_links = self.inodes[dst_ii].live_links.saturating_sub(1);
            replaced_ii = Some(dst_ii);
        }
        if old_is_dir {
            self.move_children(old_ni, old_len, new_len);
        }
        let base = old_ni * self.max_name_len;
        self.name_bytes[base..base + new_len].copy_from_slice(&self.scratch_b[..new_len]);
        self.names[old_ni].len = new_len as u16;
        let oa_range = base_range(&self.scratch_a[..old_len]);
        let nb_range = base_range(&self.scratch_b[..new_len]);
        self.record_dir_change(
            DirChangeKind::Rename {
                old_parent: old_parent_ii,
                new_parent: new_parent_ii,
                moved: old_ii as u32,
                replaced: replaced_ii.map(|r| r as u32),
                old_len: oa_range.len() as u16,
                new_len: nb_range.len() as u16,
            },
            oa_range,
            nb_range,
        );
        if let Some(dst_ii) = replaced_ii {
            self.free_inode_if_dead(dst_ii);
        }
        Ok(())
    }

    /// Refuse a rename onto name `dst`, the `new_len`-byte path in scratch
    /// B, that swaps a directory for a file or replaces one that is not
    /// empty.
    fn check_rename_dst(
        &self,
        dst: Option<usize>,
        old_is_dir: bool,
        new_len: usize,
    ) -> Result<(), DiskError> {
        let Some(dst_ni) = dst else {
            return Ok(());
        };
        let new = &self.scratch_b[..new_len];
        let dst_ii = self.names[dst_ni].inode as usize;
        let dst_is_dir = self.inodes[dst_ii].is_dir;
        if old_is_dir && !dst_is_dir {
            return Err(DiskError::NotDirectory);
        }
        if !old_is_dir && dst_is_dir {
            return Err(DiskError::IsDirectory);
        }
        if dst_is_dir
            && (0..self.names.len()).any(|k| self.names[k].used && under(self.name_slice(k), new))
        {
            return Err(DiskError::NotEmpty);
        }
        Ok(())
    }

    /// Whether every name under the directory in scratch A (`old_len`
    /// bytes) still fits once that prefix becomes the `new_len`-byte path.
    fn children_fit(&self, old_len: usize, new_len: usize) -> bool {
        (0..self.names.len()).all(|k| {
            let s = self.name_slice(k);
            !self.names[k].used
                || !under(s, &self.scratch_a[..old_len])
                || new_len + (s.len() - old_len) <= self.max_name_len
        })
    }

    /// Rewrite the names under the directory in scratch A to lie under the
    /// path in scratch B.
    fn move_children(&mut self, old_ni: usize, old_len: usize, new_len: usize) {
        for k in 0..self.names.len() {
            if !self.names[k].used || k == old_ni {
                continue;
            }
            let s_len = self.names[k].len as usize;
            let base = k * self.max_name_len;
            if under(
                &self.name_bytes[base..base + s_len],
                &self.scratch_a[..old_len],
            ) {
                self.name_bytes
                    .copy_within(base + old_len..base + s_len, base + new_len);
                self.name_bytes[base..base + new_len].copy_from_slice(&self.scratch_b[..new_len]);
                self.names[k].len = (new_len + s_len - old_len) as u16;
            }
        }
    }

    fn remove_now(&mut self, raw_path: &[u8]) -> Result<(), DiskError> {
        let len = normalize_into(raw_path, &mut self.scratch_a)?;
        if &self.scratch_a[..len] == b"/" {
            return Err(DiskError::IsDirectory);
        }
        let ni = self
            .find_name(&self.scratch_a[..len])
            .ok_or(DiskError::NotFound)?;
        let ii = self.names[ni].inode as usize;
        if self.inodes[ii].is_dir {
            return Err(DiskError::IsDirectory);
        }
        let parent_ii = self.check_parent(&self.scratch_a[..len]).unwrap_or(0);
        self.names[ni].used = false;
        self.inodes[ii].live_links = self.inodes[ii].live_links.saturating_sub(1);
        let a_range = base_range(&self.scratch_a[..len]);
        self.record_dir_change(
            DirChangeKind::Unlink {
                parent: parent_ii,
                child: ii as u32,
                name_len: a_range.len() as u16,
            },
            a_range,
            0..0,
        );
        self.free_inode_if_dead(ii);
        Ok(())
    }

    fn make_dir_now(&mut self, raw_path: &[u8]) -> Result<(), DiskError> {
        let len = normalize_into(raw_path, &mut self.scratch_a)?;
        if self.find_name(&self.scratch_a[..len]).is_some() {
            return Err(DiskError::Exists);
        }
        let parent_ii = self.check_parent(&self.scratch_a[..len])?;
        let ii = self.alloc_dir_inode()?;
        let Some(ni) = self.names.iter().position(|n| !n.used) else {
            self.inodes[ii].live_links = 0;
            self.free_inode_if_dead(ii);
            return Err(DiskError::NoSpace);
        };
        let base = ni * self.max_name_len;
        self.name_bytes[base..base + len].copy_from_slice(&self.scratch_a[..len]);
        self.names[ni] = Name {
            used: true,
            len: len as u16,
            inode: ii as u32,
        };
        let a_range = base_range(&self.scratch_a[..len]);
        self.record_dir_change(
            DirChangeKind::Mkdir {
                parent: parent_ii,
                child: ii as u32,
                name_len: a_range.len() as u16,
            },
            a_range,
            0..0,
        );
        Ok(())
    }
}

/// Whether `path` lies under the directory `dir`: longer, with `dir` and a
/// `/` before the rest.
pub(super) fn under(path: &[u8], dir: &[u8]) -> bool {
    path.len() > dir.len() && path[..dir.len()] == *dir && path[dir.len()] == b'/'
}
