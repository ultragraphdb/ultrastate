// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A disk's rates changed one at a time.

use crate::DiskFaults;

impl DiskFaults {
    /// This value with [`short_write`](Self::short_write) set, in parts per million.
    #[must_use]
    pub const fn with_short_write(mut self, per_million: u32) -> Self {
        self.short_write = per_million;
        self
    }

    /// This value with [`torn_reported`](Self::torn_reported) set, in parts per million.
    #[must_use]
    pub const fn with_torn_reported(mut self, per_million: u32) -> Self {
        self.torn_reported = per_million;
        self
    }

    /// This value with [`torn_silent`](Self::torn_silent) set, in parts per million.
    #[must_use]
    pub const fn with_torn_silent(mut self, per_million: u32) -> Self {
        self.torn_silent = per_million;
        self
    }

    /// This value with [`lost_reported`](Self::lost_reported) set, in parts per million.
    #[must_use]
    pub const fn with_lost_reported(mut self, per_million: u32) -> Self {
        self.lost_reported = per_million;
        self
    }

    /// This value with [`lost_silent`](Self::lost_silent) set, in parts per million.
    #[must_use]
    pub const fn with_lost_silent(mut self, per_million: u32) -> Self {
        self.lost_silent = per_million;
        self
    }

    /// This value with [`misdirected_write`](Self::misdirected_write) set, in parts per million.
    #[must_use]
    pub const fn with_misdirected_write(mut self, per_million: u32) -> Self {
        self.misdirected_write = per_million;
        self
    }

    /// This value with [`read_error`](Self::read_error) set, in parts per million.
    #[must_use]
    pub const fn with_read_error(mut self, per_million: u32) -> Self {
        self.read_error = per_million;
        self
    }

    /// This value with [`bit_flip`](Self::bit_flip) set, in parts per million.
    #[must_use]
    pub const fn with_bit_flip(mut self, per_million: u32) -> Self {
        self.bit_flip = per_million;
        self
    }

    /// This value with [`sync_fail`](Self::sync_fail) set, in parts per million.
    #[must_use]
    pub const fn with_sync_fail(mut self, per_million: u32) -> Self {
        self.sync_fail = per_million;
        self
    }

    /// This value with [`reserve_refused`](Self::reserve_refused) set, in parts per million.
    #[must_use]
    pub const fn with_reserve_refused(mut self, per_million: u32) -> Self {
        self.reserve_refused = per_million;
        self
    }

    /// This value with [`punch_refused`](Self::punch_refused) set, in parts per million.
    #[must_use]
    pub const fn with_punch_refused(mut self, per_million: u32) -> Self {
        self.punch_refused = per_million;
        self
    }

    /// This value with [`any_sectors`](Self::any_sectors) set.
    #[must_use]
    pub const fn with_any_sectors(mut self, any_sectors: bool) -> Self {
        self.any_sectors = any_sectors;
        self
    }
}
