// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! What `stat(2)` shows of a name.

/// What [`Disk::status`](crate::Disk::status) shows of a name, as
/// `stat(2)` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Status {
    is_dir: bool,
    size: u64,
    links: u32,
    ino: u64,
}

impl Status {
    /// The status of a directory or a file of `size` bytes, with `links`
    /// names and the inode number `ino`.
    pub(crate) const fn new(is_dir: bool, size: u64, links: u32, ino: u64) -> Self {
        Self {
            is_dir,
            size,
            links,
            ino,
        }
    }

    /// Whether the name is a directory.
    #[must_use]
    pub const fn is_dir(self) -> bool {
        self.is_dir
    }

    /// The bytes a read can reach: 0 for a directory.
    #[must_use]
    pub const fn size(self) -> u64 {
        self.size
    }

    /// How many names the file or directory has now.
    #[must_use]
    pub const fn links(self) -> u32 {
        self.links
    }

    /// Its inode number, which no other file of the disk has while it
    /// lives. The number records the order in which files were made, and
    /// is not part of the disk's [`Contents`](crate::Contents).
    #[must_use]
    pub const fn ino(self) -> u64 {
        self.ino
    }
}
