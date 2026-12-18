// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A count for diagnostics, removed from an exploration's build.

/// A count that only tests read. Under `--cfg ultrastate_explore` it holds
/// nothing and reads 0, so that an exploration keeps no history in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Count(#[cfg(not(ultrastate_explore))] u64);

impl Count {
    /// What has been counted; 0 under `--cfg ultrastate_explore`.
    pub(crate) const fn get(self) -> u64 {
        #[cfg(not(ultrastate_explore))]
        {
            self.0
        }
        #[cfg(ultrastate_explore)]
        {
            0
        }
    }

    /// Count one more.
    pub(crate) const fn one(&mut self) {
        #[cfg(not(ultrastate_explore))]
        {
            self.0 += 1;
        }
    }
}
