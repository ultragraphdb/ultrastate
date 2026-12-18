// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A disk's sizes changed one at a time, and checked.

use crate::DiskConfig;

impl DiskConfig {
    /// This value with [`max_files`](Self::max_files) set.
    #[must_use]
    pub const fn with_max_files(mut self, max_files: u32) -> Self {
        self.max_files = max_files;
        self
    }

    /// This value with [`max_dirs`](Self::max_dirs) set.
    #[must_use]
    pub const fn with_max_dirs(mut self, max_dirs: u32) -> Self {
        self.max_dirs = max_dirs;
        self
    }

    /// This value with [`max_bytes_per_file`](Self::max_bytes_per_file) set.
    #[must_use]
    pub const fn with_max_bytes_per_file(mut self, max_bytes_per_file: usize) -> Self {
        self.max_bytes_per_file = max_bytes_per_file;
        self
    }

    /// This value with [`max_name_len`](Self::max_name_len) set.
    #[must_use]
    pub const fn with_max_name_len(mut self, max_name_len: usize) -> Self {
        self.max_name_len = max_name_len;
        self
    }

    /// This value with [`write_log_entries`](Self::write_log_entries) set.
    #[must_use]
    pub const fn with_write_log_entries(mut self, write_log_entries: u32) -> Self {
        self.write_log_entries = write_log_entries;
        self
    }

    /// This value with [`write_log_bytes`](Self::write_log_bytes) set.
    #[must_use]
    pub const fn with_write_log_bytes(mut self, write_log_bytes: usize) -> Self {
        self.write_log_bytes = write_log_bytes;
        self
    }

    /// This value with [`dir_log_entries`](Self::dir_log_entries) set.
    #[must_use]
    pub const fn with_dir_log_entries(mut self, dir_log_entries: u32) -> Self {
        self.dir_log_entries = Some(dir_log_entries);
        self
    }

    /// This value with [`read_error_sectors`](Self::read_error_sectors) set.
    #[must_use]
    pub const fn with_read_error_sectors(mut self, read_error_sectors: u32) -> Self {
        self.read_error_sectors = read_error_sectors;
        self
    }

    /// This value with [`sector_size`](Self::sector_size) set.
    #[must_use]
    pub const fn with_sector_size(mut self, sector_size: u32) -> Self {
        self.sector_size = sector_size;
        self
    }

    /// This value with [`handles`](Self::handles) set.
    #[must_use]
    pub const fn with_handles(mut self, handles: u32) -> Self {
        self.handles = handles;
        self
    }

    /// This value with [`placed_faults`](Self::placed_faults) set.
    #[must_use]
    pub const fn with_placed_faults(mut self, placed_faults: u32) -> Self {
        self.placed_faults = placed_faults;
        self
    }

    /// This value with [`check_digests`](Self::check_digests) set.
    #[must_use]
    pub const fn with_check_digests(mut self, check_digests: bool) -> Self {
        self.check_digests = check_digests;
        self
    }

    /// How many inodes the disk keeps: one for each file and directory, and
    /// the root's.
    ///
    /// # Panics
    ///
    /// When the sizes cannot be built: a sector that is neither 512 nor
    /// 4096 bytes, a table larger than memory can index, a path longer than
    /// `u16::MAX` bytes, a file larger than `u32::MAX` bytes, or no room
    /// for a change to a directory.
    pub(crate) fn validate(self) -> usize {
        assert!(
            self.sector_size == 512 || self.sector_size == 4096,
            "a sector is 512 or 4096 bytes"
        );
        let inodes = (self.max_files as usize)
            .checked_add(self.max_dirs as usize)
            .and_then(|n| n.checked_add(1));
        let fits = inodes.is_some_and(|n| n.checked_mul(self.max_name_len).is_some())
            && (self.max_files as usize)
                .checked_mul(self.max_bytes_per_file)
                .is_some();
        assert!(fits, "the disk's tables are larger than memory can index");
        assert!(
            self.max_name_len <= usize::from(u16::MAX)
                && self.max_bytes_per_file <= u32::MAX as usize,
            "a path or a file is too long"
        );
        assert!(
            self.dir_log_entries() > 0,
            "the list of directory changes has room for one"
        );
        inodes.unwrap_or(0)
    }
}
