// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! How often a disk injects each fault.

mod disk_faults_with;

/// How often a [`Disk`](crate::Disk) injects each of its faults, in parts
/// per million of the operations it can strike, and one switch,
/// [`any_sectors`](Self::any_sectors), for what a power loss keeps.
///
/// A rate of 0 draws nothing from the chooser, so a world that adds a
/// fault at rate 0 asks the same decisions as before. Every rate is 0 to
/// start with, and the switch is off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DiskFaults {
    short_write: u32,
    torn_reported: u32,
    torn_silent: u32,
    lost_reported: u32,
    lost_silent: u32,
    misdirected_write: u32,
    read_error: u32,
    bit_flip: u32,
    sync_fail: u32,
    reserve_refused: u32,
    punch_refused: u32,
    any_sectors: bool,
}

impl DiskFaults {
    /// No faults, as `DiskFaults::default()` gives, in a `const`.
    pub const NONE: Self = Self {
        short_write: 0,
        torn_reported: 0,
        torn_silent: 0,
        lost_reported: 0,
        lost_silent: 0,
        misdirected_write: 0,
        read_error: 0,
        bit_flip: 0,
        sync_fail: 0,
        reserve_refused: 0,
        punch_refused: 0,
        any_sectors: false,
    };

    /// A write writes fewer bytes than asked, cut at a sector boundary,
    /// and reports how many: a short `write(2)` of the kernel or the block
    /// layer. A write within one sector is never cut.
    #[must_use]
    pub const fn short_write(self) -> u32 {
        self.short_write
    }

    /// A write leaves a prefix of whole sectors and fails: a power loss, a
    /// reset of the controller or an error of the bus in the middle of the
    /// transfer.
    #[must_use]
    pub const fn torn_reported(self) -> u32 {
        self.torn_reported
    }

    /// A write leaves a prefix of whole sectors and reports success: a
    /// drive's cache or firmware that does not write a request whole.
    #[must_use]
    pub const fn torn_silent(self) -> u32 {
        self.torn_silent
    }

    /// A write leaves nothing and fails: a write the device or the driver
    /// rejects or aborts.
    #[must_use]
    pub const fn lost_reported(self) -> u32 {
        self.lost_reported
    }

    /// A write leaves nothing and reports success: a write dropped from a
    /// drive's volatile cache, a phantom write.
    #[must_use]
    pub const fn lost_silent(self) -> u32 {
        self.lost_silent
    }

    /// A write lands at another offset of its file, whole sectors away,
    /// and reports success: firmware that writes to the wrong block.
    #[must_use]
    pub const fn misdirected_write(self) -> u32 {
        self.misdirected_write
    }

    /// A read fails at one of its sectors, which stays bad until a write
    /// or a punch covers it: an unrecoverable latent sector error.
    #[must_use]
    pub const fn read_error(self) -> u32 {
        self.read_error
    }

    /// A read flips one bit of what it returns and leaves the medium as it
    /// is: a fault of the DMA, the bus or the controller on the way.
    #[must_use]
    pub const fn bit_flip(self) -> u32 {
        self.bit_flip
    }

    /// A sync of a file or a directory fails, and what it would have
    /// covered never becomes durable, though reads still show it: a failed
    /// `fsync(2)`, after which Linux marks the dirty pages clean. A write
    /// to a file opened for durable writes carries its own sync and draws
    /// this rate too.
    #[must_use]
    pub const fn sync_fail(self) -> u32 {
        self.sync_fail
    }

    /// A reservation of space fails: a file system out of space on
    /// `fallocate(2)`.
    #[must_use]
    pub const fn reserve_refused(self) -> u32 {
        self.reserve_refused
    }

    /// A hole punch fails: a file system that does not do
    /// `FALLOC_FL_PUNCH_HOLE`.
    #[must_use]
    pub const fn punch_refused(self) -> u32 {
        self.punch_refused
    }

    /// Whether a power loss keeps any of the sectors of a write that no
    /// sync covered, each on its own, rather than a prefix of them: a drive
    /// that writes the sectors of a request in any order, or in parallel,
    /// can keep the first and the third and not the second. A write within
    /// one sector is kept whole or not at all either way.
    #[must_use]
    pub const fn any_sectors(self) -> bool {
        self.any_sectors
    }
}
