// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;

use crate::JobEnd;

/// What is known of a job that ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobReport {
    end: JobEnd,
    output: Vec<u8>,
    time: Duration,
    peak_mb: u64,
}

impl JobReport {
    /// The report of a job that ended by `end` after `time`, printed `output` and used at most
    /// `peak_mb` megabytes in a sample.
    #[must_use]
    pub const fn new(end: JobEnd, output: Vec<u8>, time: Duration, peak_mb: u64) -> Self {
        Self {
            end,
            output,
            time,
            peak_mb,
        }
    }

    /// How the job ended.
    #[must_use]
    pub const fn end(&self) -> JobEnd {
        self.end
    }

    /// Whether the command ended by itself with the status 0.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.end == JobEnd::Finished(Some(0))
    }

    /// Everything the job printed, on its standard output and its standard error in the order it
    /// wrote them; for a capped job, what it printed before the cap.
    #[must_use]
    pub fn output(&self) -> &[u8] {
        &self.output
    }

    /// How long the job ran.
    #[must_use]
    pub const fn time(&self) -> Duration {
        self.time
    }

    /// The most memory a sample found, in megabytes; 0 for a job that ended before the first.
    #[must_use]
    pub const fn peak_mb(&self) -> u64 {
        self.peak_mb
    }
}
