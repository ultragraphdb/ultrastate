// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use crate::utils::paths::join;
use crate::{Comparison, CrateReceipt, ReceiptError, ScheduledReceipt};

/// A line of the receipt list: the receipt's path from the root, the make targets that write and
/// verify it, and whether a push fails on a stale one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    file: String,
    write: String,
    verify: String,
    fails: bool,
}

impl ListRow {
    /// The column `verify` of a receipt without a verifying target.
    pub const NO_TARGET: &'static str = "-";

    /// The row of the receipt `file`, written by `write`, verified by `verify`, failing a push
    /// when stale if `fails`.
    #[must_use]
    pub fn new(file: &str, write: &str, verify: &str, fails: bool) -> Self {
        let (file, write, verify) = (file.to_owned(), write.to_owned(), verify.to_owned());
        Self {
            file,
            write,
            verify,
            fails,
        }
    }

    /// The receipt's path from the root.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The make target that writes the receipt.
    #[must_use]
    pub fn write(&self) -> &str {
        &self.write
    }

    /// The make target that verifies the receipt, or [`Self::NO_TARGET`].
    #[must_use]
    pub fn verify(&self) -> &str {
        &self.verify
    }

    /// Whether a push fails while the receipt is stale or missing.
    #[must_use]
    pub const fn fails(&self) -> bool {
        self.fails
    }

    /// The receipt's file name without `.md`.
    #[must_use]
    pub fn name(&self) -> &str {
        let name = self.file.rsplit('/').next().unwrap_or_default();
        name.strip_suffix(".md").unwrap_or(name)
    }

    /// Whether the row is that of the receipt of the scheduled models.
    #[must_use]
    pub fn scheduled(&self) -> bool {
        self.file == ScheduledReceipt::FILE
    }

    /// The status of the receipt in the checkout at `root`, its problems, and for the receipt of
    /// the scheduled models the rows without a current entry.
    pub fn compare(&self, root: &Path) -> Result<Comparison, ReceiptError> {
        if self.scheduled() {
            return ScheduledReceipt::new(root).compare();
        }
        CrateReceipt::new(join(root, &self.file)).compare(root)
    }

    /// Whether the checkout at `root` holds the crate of the row's receipt; never for the
    /// receipt of the scheduled models.
    #[must_use]
    pub fn committed(&self, root: &Path) -> bool {
        !self.scheduled() && CrateReceipt::new(join(root, &self.file)).committed()
    }
}
