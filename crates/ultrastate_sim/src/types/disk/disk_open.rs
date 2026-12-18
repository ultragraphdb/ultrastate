// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Opening and closing files.

use super::dir_change_kind::DirChangeKind;
use super::disk_paths::{base_range, normalize_into};
use super::log_kind::LogKind;
use super::name::Name;
use super::open_file::OpenFile;
use super::Disk;
use crate::{DiskError, OpenFlags, PlacedFault};

impl Disk {
    /// Open `path` under `handle`, as operation `op`. A file created here
    /// has a name that only a sync of its directory makes durable.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`] if `handle` is out of range or in use;
    /// [`DiskError::NotFound`], [`DiskError::Exists`],
    /// [`DiskError::IsDirectory`], [`DiskError::NotDirectory`] as `open(2)`
    /// gives them; [`DiskError::NoSpace`] without a free file or name;
    /// [`DiskError::Invalid`] and [`DiskError::NameTooLong`] for a path
    /// that is empty or too long; [`DiskError::Io`] for a placed fault,
    /// after the file was created if it is [`PlacedFault::FailAfter`].
    pub fn open(
        &mut self,
        handle: u32,
        path: &[u8],
        flags: OpenFlags,
        op: u64,
    ) -> Result<(), DiskError> {
        match self.take_placed(op) {
            Some(PlacedFault::FailAfter) => {
                if self.open_now(handle, path, flags).is_ok() {
                    self.undo_open(handle);
                }
                self.counters.placed_fail_after.one();
                Err(DiskError::Io)
            }
            Some(_) => {
                self.counters.placed_fail.one();
                Err(DiskError::Io)
            }
            None => self.open_now(handle, path, flags),
        }
    }

    /// Close `handle`, as operation `op`. A file that has no name left is
    /// gone once no handle holds it.
    ///
    /// # Errors
    ///
    /// [`DiskError::BadHandle`] if no file is open under `handle`;
    /// [`DiskError::Io`] for a placed fault, after the file was closed.
    pub fn close(&mut self, handle: u32, op: u64) -> Result<(), DiskError> {
        let placed = self.take_placed(op);
        let _: OpenFile = self.open_file(handle)?;
        self.undo_open(handle);
        match placed {
            Some(PlacedFault::FailAfter) => {
                self.counters.placed_fail_after.one();
                Err(DiskError::Io)
            }
            Some(_) => {
                self.counters.placed_fail.one();
                Err(DiskError::Io)
            }
            None => Ok(()),
        }
    }

    /// The file open under `handle`.
    pub(super) fn open_file(&self, handle: u32) -> Result<OpenFile, DiskError> {
        self.open_slots
            .get(handle as usize)
            .and_then(|s| *s)
            .ok_or(DiskError::BadHandle)
    }

    fn open_now(
        &mut self,
        handle: u32,
        raw_path: &[u8],
        flags: OpenFlags,
    ) -> Result<(), DiskError> {
        if !matches!(self.open_slots.get(handle as usize), Some(None)) {
            return Err(DiskError::BadHandle);
        }
        let len = normalize_into(raw_path, &mut self.scratch_a)?;
        if let Some(ni) = self.find_name(&self.scratch_a[..len]) {
            return self.open_existing(handle, ni, flags);
        }
        if !flags.create() || flags.directory() {
            return Err(DiskError::NotFound);
        }
        let parent_ii = self.check_parent(&self.scratch_a[..len])?;
        let ii = self.alloc_file_inode()?;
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
        self.inodes[ii].opens += 1;
        self.open_slots[handle as usize] = Some(OpenFile {
            inode: ii as u32,
            flags,
        });
        let a_range = base_range(&self.scratch_a[..len]);
        self.record_dir_change(
            DirChangeKind::Create {
                parent: parent_ii,
                child: ii as u32,
                name_len: a_range.len() as u16,
            },
            a_range,
            0..0,
        );
        Ok(())
    }

    /// Open the file or directory that name `ni` already names.
    fn open_existing(&mut self, handle: u32, ni: usize, flags: OpenFlags) -> Result<(), DiskError> {
        if flags.create() && flags.exclusive() {
            return Err(DiskError::Exists);
        }
        let ii = self.names[ni].inode as usize;
        if self.inodes[ii].is_dir {
            if flags.write() || flags.truncate() || flags.create() {
                return Err(DiskError::IsDirectory);
            }
        } else {
            if flags.directory() {
                return Err(DiskError::NotDirectory);
            }
            if flags.truncate() {
                self.push_log_entry(ii, LogKind::Truncate, &[]);
            }
        }
        self.inodes[ii].opens += 1;
        self.open_slots[handle as usize] = Some(OpenFile {
            inode: ii as u32,
            flags,
        });
        Ok(())
    }

    /// Drop the handle `handle`, if it holds a file, and the file if
    /// nothing else keeps it.
    fn undo_open(&mut self, handle: u32) {
        if let Some(entry) = self
            .open_slots
            .get_mut(handle as usize)
            .and_then(Option::take)
        {
            let ii = entry.inode as usize;
            self.inodes[ii].opens = self.inodes[ii].opens.saturating_sub(1);
            self.free_inode_if_dead(ii);
        }
    }
}
