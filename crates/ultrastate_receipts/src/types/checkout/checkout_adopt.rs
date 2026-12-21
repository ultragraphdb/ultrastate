// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Taking over the receipts and records an earlier run kept.

use std::path::Path;

use crate::utils::paths::{join, shown};
use crate::utils::text_files::write_whole;
use crate::{Checkout, Comparison, ListRow, ProofRecord, ReceiptError, Status};

/// A receipt or record the checkout may take over.
enum Candidate<'a> {
    /// A receipt of the list.
    Row(&'a ListRow),
    /// The proof record of an example with a proof's folder.
    Record(ProofRecord),
}

impl Candidate<'_> {
    /// Its path from the root.
    fn name(&self, root: &Path) -> String {
        match self {
            Self::Row(row) => row.file().to_owned(),
            Self::Record(record) => shown(&record.file(), root),
        }
    }

    /// Whether it is the receipt of the scheduled models.
    fn scheduled(&self) -> bool {
        match self {
            Self::Row(row) => row.scheduled(),
            Self::Record(_) => false,
        }
    }

    /// Its comparison with the checkout at `root`.
    fn compare(&self, root: &Path) -> Result<Comparison, ReceiptError> {
        match self {
            Self::Row(row) => row.compare(root),
            Self::Record(record) => record.compare(root),
        }
    }
}

impl Checkout {
    /// Copies from `folder`, which holds receipts and records at their paths in the checkout,
    /// each one that is current where the checkout's is not, and a receipt of the scheduled
    /// models also when it has fewer stale rows. Returns a line for each one taken over.
    pub fn adopt(&self, folder: &Path) -> Result<Vec<String>, ReceiptError> {
        let mut candidates: Vec<Candidate<'_>> = self.rows.iter().map(Candidate::Row).collect();
        candidates.extend(
            self.proof_records()
                .into_iter()
                .filter(|record| join(record.example(), "proof").is_dir())
                .map(Candidate::Record),
        );
        let mut adopted = Vec::new();
        for candidate in candidates {
            let (name, scheduled) = (candidate.name(&self.root), candidate.scheduled());
            let compare = || candidate.compare(&self.root);
            let (kept, file) = (join(folder, &name), join(&self.root, &name));
            if !kept.is_file() {
                continue;
            }
            let before = compare()?;
            if before.status() == Status::Current {
                continue;
            }
            // The comparison reads the checkout, so the kept file takes the place of the
            // checkout's and leaves it again unless it is better.
            let former = std::fs::read(&file).ok();
            if let Some(parent) = file.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| ReceiptError::io(parent, &error))?;
            }
            let bytes = std::fs::read(&kept).map_err(|error| ReceiptError::io(&kept, &error))?;
            write_whole(&file, &bytes)?;
            let after = compare()?;
            let fewer = after.stale_rows().len() < before.stale_rows().len();
            if after.status() == Status::Current || (scheduled && fewer) {
                adopted.push(format!("adopted {name}, {}", after.status()));
            } else if let Some(former) = former {
                write_whole(&file, &former)?;
            } else {
                std::fs::remove_file(&file).map_err(|error| ReceiptError::io(&file, &error))?;
            }
        }
        Ok(adopted)
    }
}
