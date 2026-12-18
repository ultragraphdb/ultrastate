// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Paths, names, and the inodes they name.

use super::inode::Inode;
use super::Disk;
use crate::DiskError;
use core::ops::Range;

/// Where the last part of `path` lies in it.
pub(super) fn base_range(path: &[u8]) -> Range<usize> {
    let pos = path.iter().rposition(|&b| b == b'/').unwrap_or(0);
    pos + 1..path.len()
}

/// `raw` as a whole path into `dst`, and its length: one `/` between
/// parts, a leading one, none at the end, and no `.`. A relative path is
/// the root's, the one working directory. A trailing NUL is dropped.
pub(crate) fn normalize_into(raw: &[u8], dst: &mut [u8]) -> Result<usize, DiskError> {
    let trimmed = raw.strip_suffix(&[0]).unwrap_or(raw);
    if trimmed.is_empty() || dst.is_empty() {
        return Err(DiskError::Invalid);
    }
    dst[0] = b'/';
    let mut out = 1usize;
    let parts = trimmed.split(|b| *b == b'/');
    for part in parts.filter(|part| !part.is_empty() && *part != b".") {
        let sep = usize::from(out > 1);
        if out + sep + part.len() > dst.len() {
            return Err(DiskError::NameTooLong);
        }
        if sep == 1 {
            dst[out] = b'/';
        }
        dst[out + sep..out + sep + part.len()].copy_from_slice(part);
        out += sep + part.len();
    }
    Ok(out)
}

/// The path of the directory that holds `path`, a whole path.
pub(super) fn parent_of(path: &[u8]) -> &[u8] {
    match path.iter().rposition(|&b| b == b'/') {
        Some(0) | None => b"/",
        Some(pos) => &path[..pos],
    }
}

impl Disk {
    /// The bytes of live name `i`.
    pub(super) fn name_slice(&self, i: usize) -> &[u8] {
        let base = i * self.max_name_len;
        &self.name_bytes[base..base + self.names[i].len as usize]
    }

    /// The live name that is `path`.
    pub(super) fn find_name(&self, path: &[u8]) -> Option<usize> {
        (0..self.names.len()).find(|&i| self.names[i].used && self.name_slice(i) == path)
    }

    /// The inode of the directory that holds `path`.
    pub(super) fn check_parent(&self, path: &[u8]) -> Result<u32, DiskError> {
        let pi = self.find_name(parent_of(path)).ok_or(DiskError::NotFound)?;
        let parent_ii = self.names[pi].inode;
        if !self.inodes[parent_ii as usize].is_dir {
            return Err(DiskError::NotDirectory);
        }
        Ok(parent_ii)
    }

    /// A free inode and a free data slot, zeroed, for a new file.
    pub(super) fn alloc_file_inode(&mut self) -> Result<usize, DiskError> {
        let di = self
            .data_used
            .iter()
            .position(|&u| !u)
            .ok_or(DiskError::NoSpace)?;
        let ii = self
            .inodes
            .iter()
            .position(|i| !i.used)
            .ok_or(DiskError::NoSpace)?;
        self.data_used[di] = true;
        let d_off = di * self.max_bytes_per_file;
        self.durable_data[d_off..d_off + self.max_bytes_per_file].fill(0);
        self.stale(di);
        self.clear_poisoned_inode(di);
        self.inodes[ii] = Inode {
            used: true,
            data_idx: di as u32,
            live_links: 1,
            ino: self.next_ino,
            ..Inode::EMPTY
        };
        self.next_ino += 1;
        Ok(ii)
    }

    /// A free inode for a new directory.
    pub(super) fn alloc_dir_inode(&mut self) -> Result<usize, DiskError> {
        let ii = self
            .inodes
            .iter()
            .position(|i| !i.used)
            .ok_or(DiskError::NoSpace)?;
        self.inodes[ii] = Inode {
            used: true,
            is_dir: true,
            live_links: 1,
            ino: self.next_ino,
            ..Inode::EMPTY
        };
        self.next_ino += 1;
        Ok(ii)
    }

    /// Free inode `ii` if nothing keeps it: no name, live or durable, no
    /// handle, and no unsynced change to a directory that names it.
    pub(super) fn free_inode_if_dead(&mut self, ii: usize) {
        let ino = &mut self.inodes[ii];
        if ino.used
            && ino.live_links == 0
            && ino.durable_links == 0
            && ino.opens == 0
            && ino.dir_log_refs == 0
        {
            let ino_num = ino.ino;
            let is_dir = ino.is_dir;
            let di = ino.data_idx as usize;
            *ino = Inode::EMPTY;
            if !is_dir {
                self.data_used[di] = false;
                self.clear_poisoned_inode(di);
            }
            self.purge_inode_log(ii);
            self.clear_read_errors_for_inode(ino_num);
        }
    }
}
