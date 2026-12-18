// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Ends a run's search when one of its threads unwinds.

use crate::utils::pool::Pool;

/// Aborts `pool` if dropped while its thread panics, so that no other thread waits for ever on
/// work the panicking thread held.
pub(crate) struct UnwindGuard<'a, J> {
    pub(crate) pool: &'a Pool<J>,
}

impl<J> Drop for UnwindGuard<'_, J> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.pool.abort();
        }
    }
}
