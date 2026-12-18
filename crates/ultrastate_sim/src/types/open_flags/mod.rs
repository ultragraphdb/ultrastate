// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! How a file is opened.

/// How a file is opened by [`Disk::open`](crate::Disk::open).
///
/// A file opened [`durable`](Self::durable) has each completed write made
/// durable before the write returns, whole: no power loss can lose or tear
/// it, and it fails as a sync does. Its name still needs a sync of its
/// directory. The disk is stronger here than a real system in two ways: such
/// a write also makes durable whatever else of the file was written and not
/// yet synced, where a kernel syncs only the range written, and it is never
/// torn, where real media can keep a part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct OpenFlags {
    read: bool,
    write: bool,
    create: bool,
    exclusive: bool,
    truncate: bool,
    directory: bool,
    durable: bool,
}

impl OpenFlags {
    /// No flag set.
    pub const NONE: Self = Self {
        read: false,
        write: false,
        create: false,
        exclusive: false,
        truncate: false,
        directory: false,
        durable: false,
    };

    /// Reads are allowed.
    #[must_use]
    pub const fn read(self) -> bool {
        self.read
    }

    /// This value with [`read`](Self::read) set.
    #[must_use]
    pub const fn with_read(mut self, read: bool) -> Self {
        self.read = read;
        self
    }

    /// Writes, reservations and punches are allowed.
    #[must_use]
    pub const fn write(self) -> bool {
        self.write
    }

    /// This value with [`write`](Self::write) set.
    #[must_use]
    pub const fn with_write(mut self, write: bool) -> Self {
        self.write = write;
        self
    }

    /// A file is created if the name is free.
    #[must_use]
    pub const fn create(self) -> bool {
        self.create
    }

    /// This value with [`create`](Self::create) set.
    #[must_use]
    pub const fn with_create(mut self, create: bool) -> Self {
        self.create = create;
        self
    }

    /// With `create`, an existing name is refused.
    #[must_use]
    pub const fn exclusive(self) -> bool {
        self.exclusive
    }

    /// This value with [`exclusive`](Self::exclusive) set.
    #[must_use]
    pub const fn with_exclusive(mut self, exclusive: bool) -> Self {
        self.exclusive = exclusive;
        self
    }

    /// An existing file is emptied, as an unsynced change.
    #[must_use]
    pub const fn truncate(self) -> bool {
        self.truncate
    }

    /// This value with [`truncate`](Self::truncate) set.
    #[must_use]
    pub const fn with_truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }

    /// The name must be a directory: one is opened to be synced.
    #[must_use]
    pub const fn directory(self) -> bool {
        self.directory
    }

    /// This value with [`directory`](Self::directory) set.
    #[must_use]
    pub const fn with_directory(mut self, directory: bool) -> Self {
        self.directory = directory;
        self
    }

    /// Each completed write is durable at once, as with `O_DSYNC`.
    #[must_use]
    pub const fn durable(self) -> bool {
        self.durable
    }

    /// This value with [`durable`](Self::durable) set.
    #[must_use]
    pub const fn with_durable(mut self, durable: bool) -> Self {
        self.durable = durable;
        self
    }
}
