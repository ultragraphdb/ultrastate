// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Status;

/// The outcome of comparing one record with the checkout: its status, one sentence for each
/// problem, and for the receipt of the scheduled models the rows without a current entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comparison {
    status: Status,
    problems: Vec<String>,
    stale_rows: Vec<String>,
}

impl Comparison {
    /// The outcome with `status` and `problems`, and no stale rows.
    #[must_use]
    pub const fn new(status: Status, problems: Vec<String>) -> Self {
        let stale_rows = Vec::new();
        Self {
            status,
            problems,
            stale_rows,
        }
    }

    /// The outcome with the scheduled rows `stale_rows` besides.
    #[must_use]
    pub fn with_stale_rows(mut self, stale_rows: Vec<String>) -> Self {
        self.stale_rows = stale_rows;
        self
    }

    /// The status of the record.
    #[must_use]
    pub const fn status(&self) -> Status {
        self.status
    }

    /// One sentence for each problem, in the order they were found.
    #[must_use]
    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    /// The scheduled rows without a current entry, in the table's order.
    #[must_use]
    pub fn stale_rows(&self) -> &[String] {
        &self.stale_rows
    }
}
