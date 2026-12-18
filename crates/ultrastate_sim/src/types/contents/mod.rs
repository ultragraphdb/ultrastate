// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a disk holds, without how it came about.

mod contents_debug;
mod contents_hash;
mod contents_part_eq;

use super::disk::normalize_into;
use crate::{DiskConfig, DiskError};

/// One file or directory: its path, of `path_len` bytes in slot `slot` of
/// the paths, and for a file its bytes, `len` of them in data slot `data`.
#[derive(Clone, Copy)]
struct Entry {
    path_len: usize,
    file: Option<(usize, usize)>,
}

/// What the files and directories of a disk hold, as a read shows it, and
/// whether all of it is durable: a value, which holds nothing of how the
/// contents came about, no clock, no count, no number of an operation, so
/// that two disks that hold the same compare equal. The root is not an
/// entry: every disk has it.
///
/// [`Disk::contents`](crate::Disk::contents) takes it from a disk, and
/// [`Disk::from_contents`](crate::Disk::from_contents) starts a disk from
/// it. A value made by [`Contents::new`] holds room for everything a disk
/// of that [`DiskConfig`] can hold, so that
/// [`Disk::contents_into`](crate::Disk::contents_into) fills it without
/// allocating.
#[derive(Clone)]
pub struct Contents {
    entries: Box<[Entry]>,
    order: Box<[usize]>,
    len: usize,
    files: usize,
    max_files: usize,
    paths: Box<[u8]>,
    data: Box<[u8]>,
    scratch: Box<[u8]>,
    max_name_len: usize,
    max_bytes: usize,
    durable: bool,
}

impl Contents {
    /// No files and no directories, all of it durable, with room for what
    /// a disk of `config` can hold.
    #[must_use]
    pub fn new(config: DiskConfig) -> Self {
        let max_files = config.max_files() as usize;
        let nodes = max_files + config.max_dirs() as usize;
        let max_name_len = config.max_name_len();
        let max_bytes = config.max_bytes_per_file();
        Self {
            entries: vec![
                Entry {
                    path_len: 0,
                    file: None
                };
                nodes
            ]
            .into_boxed_slice(),
            order: vec![0; nodes].into_boxed_slice(),
            len: 0,
            files: 0,
            max_files,
            paths: vec![0; nodes * max_name_len].into_boxed_slice(),
            data: vec![0; max_files * max_bytes].into_boxed_slice(),
            scratch: vec![0; max_name_len].into_boxed_slice(),
            max_name_len,
            max_bytes,
            durable: true,
        }
    }

    /// Add the file `path` holding `bytes`.
    ///
    /// # Errors
    ///
    /// [`DiskError::Exists`] if `path` is an entry already;
    /// [`DiskError::NoSpace`] without room for another file or for
    /// `bytes`; [`DiskError::Invalid`] for an empty path or the root;
    /// [`DiskError::NameTooLong`].
    pub fn add_file(&mut self, path: &[u8], bytes: &[u8]) -> Result<(), DiskError> {
        let into = self.insert(path, Some(bytes.len()))?;
        into.copy_from_slice(bytes);
        Ok(())
    }

    /// Add the directory `path`.
    ///
    /// # Errors
    ///
    /// As [`add_file`](Self::add_file).
    pub fn add_dir(&mut self, path: &[u8]) -> Result<(), DiskError> {
        let _: &mut [u8] = self.insert(path, None)?;
        Ok(())
    }

    /// How many files and directories there are, the root not counted.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether there is nothing but the root.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether all of it is durable: a power loss would leave it as it is.
    #[must_use]
    pub const fn durable(&self) -> bool {
        self.durable
    }

    /// The whole path of the `i`-th entry, in the order of the paths'
    /// bytes, as `/dir/name`: a directory comes before what it holds.
    ///
    /// # Panics
    ///
    /// For `i` past [`len`](Self::len).
    #[must_use]
    pub fn path(&self, i: usize) -> &[u8] {
        assert!(i < self.len, "entry {i} of {}", self.len);
        let slot = self.order[i];
        let at = slot * self.max_name_len;
        &self.paths[at..at + self.entries[slot].path_len]
    }

    /// The bytes of the `i`-th entry, or `None` for a directory.
    ///
    /// # Panics
    ///
    /// For `i` past [`len`](Self::len).
    #[must_use]
    pub fn bytes(&self, i: usize) -> Option<&[u8]> {
        assert!(i < self.len, "entry {i} of {}", self.len);
        self.entries[self.order[i]]
            .file
            .map(|(data, len)| &self.data[data * self.max_bytes..data * self.max_bytes + len])
    }

    /// The bytes of the file `path`, given whole, as `/dir/name`.
    #[must_use]
    pub fn file(&self, path: &[u8]) -> Option<&[u8]> {
        let i = self.find(path).ok()?;
        self.bytes(i)
    }

    /// Where the entry `path` is, or would go.
    fn find(&self, path: &[u8]) -> Result<usize, usize> {
        let order = &self.order[..self.len];
        order.binary_search_by(|&slot| {
            let at = slot * self.max_name_len;
            self.paths[at..at + self.entries[slot].path_len].cmp(path)
        })
    }

    /// Nothing, and `durable` for whether all of it is durable.
    pub(crate) fn clear(&mut self, durable: bool) {
        self.len = 0;
        self.files = 0;
        self.durable = durable;
    }

    /// Whether it has room for all a disk of `config` can hold.
    pub(crate) fn fits(&self, config: DiskConfig) -> bool {
        let max_files = config.max_files() as usize;
        self.entries.len() >= max_files + config.max_dirs() as usize
            && self.max_name_len >= config.max_name_len()
            && self.max_bytes >= config.max_bytes_per_file()
            && self.max_files >= max_files
    }

    /// A new entry `path`, a file of `len` bytes or a directory, in its
    /// place in the order; the room for the file's bytes.
    pub(crate) fn insert(
        &mut self,
        path: &[u8],
        len: Option<usize>,
    ) -> Result<&mut [u8], DiskError> {
        let n = normalize_into(path, &mut self.scratch)?;
        if n == 1 {
            return Err(DiskError::Invalid);
        }
        let Err(place) = self.find(&self.scratch[..n]) else {
            return Err(DiskError::Exists);
        };
        let full = self.len == self.entries.len();
        let no_data = len.is_some_and(|l| l > self.max_bytes || self.files == self.max_files);
        if full || no_data {
            return Err(DiskError::NoSpace);
        }
        let slot = self.len;
        let at = slot * self.max_name_len;
        self.paths[at..at + n].copy_from_slice(&self.scratch[..n]);
        let file = len.map(|l| (self.files, l));
        self.entries[slot] = Entry { path_len: n, file };
        self.order.copy_within(place..self.len, place + 1);
        self.order[place] = slot;
        self.len += 1;
        let Some((data, l)) = file else {
            return Ok(&mut []);
        };
        self.files += 1;
        let start = data * self.max_bytes;
        Ok(&mut self.data[start..start + l])
    }
}
