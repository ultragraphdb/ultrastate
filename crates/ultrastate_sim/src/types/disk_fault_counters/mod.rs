// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! The faults a disk injected, by kind.

use super::count::Count;

/// How many faults of each kind a [`Disk`](crate::Disk) injected, by rate
/// or by place. For tests: under `--cfg ultrastate_explore` every count
/// reads 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiskFaultCounters {
    pub(crate) short_write: Count,
    pub(crate) torn_reported: Count,
    pub(crate) torn_silent: Count,
    pub(crate) lost_reported: Count,
    pub(crate) lost_silent: Count,
    pub(crate) misdirected_write: Count,
    pub(crate) misdirected_read: Count,
    pub(crate) read_error: Count,
    pub(crate) bit_flip: Count,
    pub(crate) sync_fail: Count,
    pub(crate) reserve_refused: Count,
    pub(crate) punch_refused: Count,
    pub(crate) placed_fail: Count,
    pub(crate) placed_fail_after: Count,
}

impl DiskFaultCounters {
    /// Writes cut short at a sector boundary.
    #[must_use]
    pub const fn short_write(self) -> u64 {
        self.short_write.get()
    }

    /// Writes torn and reported.
    #[must_use]
    pub const fn torn_reported(self) -> u64 {
        self.torn_reported.get()
    }

    /// Writes torn silently.
    #[must_use]
    pub const fn torn_silent(self) -> u64 {
        self.torn_silent.get()
    }

    /// Writes lost and reported.
    #[must_use]
    pub const fn lost_reported(self) -> u64 {
        self.lost_reported.get()
    }

    /// Writes lost silently.
    #[must_use]
    pub const fn lost_silent(self) -> u64 {
        self.lost_silent.get()
    }

    /// Writes put elsewhere in their file.
    #[must_use]
    pub const fn misdirected_write(self) -> u64 {
        self.misdirected_write.get()
    }

    /// Reads taken from elsewhere in their file.
    #[must_use]
    pub const fn misdirected_read(self) -> u64 {
        self.misdirected_read.get()
    }

    /// Reads that found a bad sector.
    #[must_use]
    pub const fn read_error(self) -> u64 {
        self.read_error.get()
    }

    /// Reads with a bit flipped.
    #[must_use]
    pub const fn bit_flip(self) -> u64 {
        self.bit_flip.get()
    }

    /// Syncs failed by rate, and durable writes whose sync failed.
    #[must_use]
    pub const fn sync_fail(self) -> u64 {
        self.sync_fail.get()
    }

    /// Reservations refused.
    #[must_use]
    pub const fn reserve_refused(self) -> u64 {
        self.reserve_refused.get()
    }

    /// Hole punches refused.
    #[must_use]
    pub const fn punch_refused(self) -> u64 {
        self.punch_refused.get()
    }

    /// Operations failed by a placed [`PlacedFault::Fail`](crate::PlacedFault::Fail),
    /// or by another placed fault that does not fit the operation.
    #[must_use]
    pub const fn placed_fail(self) -> u64 {
        self.placed_fail.get()
    }

    /// Operations that took effect and failed, by a placed
    /// [`PlacedFault::FailAfter`](crate::PlacedFault::FailAfter).
    #[must_use]
    pub const fn placed_fail_after(self) -> u64 {
        self.placed_fail_after.get()
    }
}
