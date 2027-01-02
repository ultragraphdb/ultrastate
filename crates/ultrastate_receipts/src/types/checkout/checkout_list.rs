// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the receipt list leaves out or marks wrongly.

use std::path::PathBuf;

use crate::utils::paths::{join, shown};
use crate::{Checkout, CrateReceipt, ReceiptError, ReceiptList, SpecPaths};

impl Checkout {
    /// One sentence for each receipt and each committed crate that the list leaves out, and for
    /// each row that marks a committed crate as `reports`, or another one as `fails`.
    pub fn list_problems(&self) -> Result<Vec<String>, ReceiptError> {
        let list = ReceiptList::FILE;
        let listed: Vec<PathBuf> = self
            .rows
            .iter()
            .map(|row| join(&self.root, row.file()))
            .collect();
        let mut known = listed.clone();
        known.extend(self.proof_records().iter().map(|record| record.file()));
        known.extend(self.rocq_proofs().iter().map(|proof| proof.file()));
        let cores = self.core_receipts();
        known.extend(cores.iter().map(|receipt| receipt.file()));
        known.extend(self.cluster_receipts().iter().map(|receipt| receipt.file()));
        let core_crates = core_crate_folders(&cores);
        let mut out = Vec::new();
        for kind in CrateReceipt::KINDS {
            for file in self
                .files
                .iter()
                .filter(|file| file.to_string_lossy().ends_with(kind))
            {
                if !known.contains(file) {
                    out.push(format!("{} is not in {list}", shown(file, &self.root)));
                }
            }
        }
        for example in &self.examples {
            let out_folder = SpecPaths::read(example)?.out().to_path_buf();
            let mut manifests: Vec<PathBuf> = std::fs::read_dir(&out_folder)
                .map(|entries| {
                    entries
                        .filter_map(Result::ok)
                        .map(|entry| entry.path().join("Cargo.toml"))
                        .filter(|manifest| manifest.is_file())
                        .collect()
                })
                .unwrap_or_default();
            manifests.sort();
            for manifest in manifests {
                let crate_folder = manifest.parent().map(PathBuf::from).unwrap_or_default();
                let name = crate_folder
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                let receipt =
                    crate_folder.with_file_name(format!("{name}{}", CrateReceipt::KINDS[0]));
                if !name.ends_with("_check")
                    && !listed.contains(&receipt)
                    && !core_crates.contains(&crate_folder)
                {
                    let shown = shown(&crate_folder, &self.root);
                    out.push(format!("the crate {shown} has no receipt in {list}"));
                }
            }
        }
        for row in &self.rows {
            let committed = row.committed(&self.root);
            if committed != row.fails() {
                let mark = if row.fails() { "fails" } else { "reports" };
                let not = if committed { "" } else { "not " };
                let file = row.file();
                out.push(format!(
                    "{list} marks {file} `{mark}`, but its crate is {not}committed"
                ));
            }
        }
        Ok(out)
    }
}

/// Resolved crate folders covered by existing `rocq/core.receipt.md` files (including stale ones,
/// which `report_cores` reports instead of `conformance/receipts.tsv`).
fn core_crate_folders(cores: &[crate::CoreReceipt]) -> Vec<PathBuf> {
    cores
        .iter()
        .filter_map(|receipt| {
            let config = receipt.read_config().ok()?;
            receipt.crate_folder(config.crate_name()).ok()
        })
        .collect()
}
