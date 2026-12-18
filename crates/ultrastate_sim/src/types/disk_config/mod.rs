// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The sizes a disk is built with.

mod disk_config_with;

/// The sizes a [`Disk`](crate::Disk) is built with. The disk allocates all
/// of its memory from them when it is built, and none in a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiskConfig {
    max_files: u32,
    max_dirs: u32,
    max_bytes_per_file: usize,
    max_name_len: usize,
    write_log_entries: u32,
    write_log_bytes: usize,
    dir_log_entries: Option<u32>,
    read_error_sectors: u32,
    sector_size: u32,
    handles: u32,
    placed_faults: u32,
    check_digests: bool,
}

impl DiskConfig {
    /// A disk of nothing: no files, no directories but the root, no
    /// handles, and no room for unsynced writes, so that each write is
    /// durable at once. Sectors of 512 bytes, room for 64 placed faults,
    /// and a list of directory changes as long as
    /// [`dir_log_entries`](Self::dir_log_entries) says.
    pub const BASE: Self = Self {
        max_files: 0,
        max_dirs: 0,
        max_bytes_per_file: 0,
        max_name_len: 0,
        write_log_entries: 0,
        write_log_bytes: 0,
        dir_log_entries: None,
        read_error_sectors: 0,
        sector_size: 512,
        handles: 0,
        placed_faults: 64,
        check_digests: false,
    };

    /// Files the disk can hold.
    #[must_use]
    pub const fn max_files(self) -> u32 {
        self.max_files
    }

    /// Directories the disk can hold, the root not counted.
    #[must_use]
    pub const fn max_dirs(self) -> u32 {
        self.max_dirs
    }

    /// Bytes each file can hold: a write past them is refused as on a full
    /// disk.
    #[must_use]
    pub const fn max_bytes_per_file(self) -> usize {
        self.max_bytes_per_file
    }

    /// The longest path, in bytes, with its leading `/`.
    #[must_use]
    pub const fn max_name_len(self) -> usize {
        self.max_name_len
    }

    /// The changes to files, writes among them, that the disk keeps
    /// unsynced; with more, the oldest becomes durable.
    #[must_use]
    pub const fn write_log_entries(self) -> u32 {
        self.write_log_entries
    }

    /// The bytes of unsynced writes the disk keeps; a write of more becomes
    /// durable at once.
    #[must_use]
    pub const fn write_log_bytes(self) -> usize {
        self.write_log_bytes
    }

    /// The changes to directories the disk keeps unsynced: as set, or four
    /// for each file and directory the disk can hold, the root included,
    /// and at least 64.
    #[must_use]
    pub const fn dir_log_entries(self) -> u32 {
        match self.dir_log_entries {
            Some(n) => n,
            None => {
                let nodes = self.max_files as u64 + self.max_dirs as u64 + 1;
                let derived = nodes * 4;
                if derived < 64 {
                    64
                } else if derived > u32::MAX as u64 {
                    u32::MAX
                } else {
                    derived as u32
                }
            }
        }
    }

    /// The bad sectors the disk keeps track of at once; a read error when
    /// all are taken fails the read and marks nothing.
    #[must_use]
    pub const fn read_error_sectors(self) -> u32 {
        self.read_error_sectors
    }

    /// The size of a sector in bytes: 512 or 4096.
    #[must_use]
    pub const fn sector_size(self) -> u32 {
        self.sector_size
    }

    /// The handles under which files are open at once, `0..handles`.
    #[must_use]
    pub const fn handles(self) -> u32 {
        self.handles
    }

    /// The faults that can be placed at once.
    #[must_use]
    pub const fn placed_faults(self) -> u32 {
        self.placed_faults
    }

    /// Whether every digest the disk kept is compared with a fresh one each
    /// time it is used: a test mode, which finds a change that did not
    /// drop the digest it made stale.
    #[must_use]
    pub const fn check_digests(self) -> bool {
        self.check_digests
    }
}

impl Default for DiskConfig {
    fn default() -> Self {
        Self::BASE
    }
}
