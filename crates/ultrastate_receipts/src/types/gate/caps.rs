// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

/// What one job may use before it is ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caps {
    memory_mb: u64,
    time: Duration,
}

impl Caps {
    /// The caps of `memory_mb` megabytes (of 1024 * 1024 bytes) and of `time` by the clock on the
    /// wall. The memory is the sum of the resident sizes of the job's processes, in which pages
    /// they share count for each, and of the output the gate holds for it.
    #[must_use]
    pub const fn new(memory_mb: u64, time: Duration) -> Self {
        Self { memory_mb, time }
    }

    /// The cap of memory in megabytes.
    #[must_use]
    pub const fn memory_mb(&self) -> u64 {
        self.memory_mb
    }

    /// The cap of time.
    #[must_use]
    pub const fn time(&self) -> Duration {
        self.time
    }
}

impl Default for Caps {
    /// 4096 megabytes and 300 seconds.
    fn default() -> Self {
        Self::new(4096, Duration::from_secs(300))
    }
}
