// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A checkout's receipts and proof records, compared with the files they name.
//!
//! The receipt list, `conformance/receipts.tsv`, names the receipts of the generated crates, the
//! files of the further models explored and the receipt of the conformance gate's scheduled
//! models. The records of the TLAPS proofs, `proof/proof.receipt.md`, are found beside each
//! The records of the TLAPS proofs, `proof/proof.receipt.md`, are found beside each
//! specification's `config.path`, and those of the Rocq proofs, `rocq/rocq.receipt.md`, and core
//! receipts, `rocq/core.receipt.md`, anywhere in the checkout. Nothing here runs a check, builds
//! or reads git.

mod checkout_adopt;
mod checkout_list;
mod checkout_report;
mod checkout_targets;

use std::path::{Path, PathBuf};

use crate::utils::paths::repository_files;
use crate::{
    ClusterReceipt, CoreReceipt, ListRow, ProofRecord, ReceiptError, ReceiptList, RocqProof,
    SpecPaths,
};

pub use checkout_report::Report;
pub use checkout_targets::Targets;

/// The make target that checks the proofs and writes their records.
pub const PROVE: &str = "check-proofs";

/// The make target that checks the Rocq proofs and writes their records.
pub const PROVE_ROCQ: &str = "check-rocq-proofs";

/// The receipts and the specifications of the checkout at a root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkout {
    root: PathBuf,
    rows: Vec<ListRow>,
    examples: Vec<PathBuf>,
    files: Vec<PathBuf>,
    library: Option<PathBuf>,
}

impl Checkout {
    /// The checkout at `root`: its receipt list, and the folder of each `config.path` below it.
    /// An error when the list cannot be read.
    pub fn open(root: &Path) -> Result<Self, ReceiptError> {
        let root = root
            .canonicalize()
            .map_err(|error| ReceiptError::io(root, &error))?;
        let rows = ReceiptList::read(&root)?.rows().to_vec();
        let files = repository_files(&root)?;
        let mut examples: Vec<PathBuf> = files
            .iter()
            .filter(|file| file.file_name().is_some_and(|name| name == SpecPaths::FILE))
            .filter_map(|file| file.parent().map(Path::to_path_buf))
            .collect();
        examples.sort();
        Ok(Self {
            root,
            rows,
            examples,
            files,
            library: None,
        })
    }

    /// The checkout with its Rocq proofs over the shared library in the folder `library`, where one
    /// is given, instead of the root's own.
    #[must_use]
    pub fn with_library(mut self, library: Option<PathBuf>) -> Self {
        self.library = library;
        self
    }

    /// The root, as an absolute path without links.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The rows of the receipt list.
    #[must_use]
    pub fn rows(&self) -> &[ListRow] {
        &self.rows
    }

    /// The folder of each specification, which holds its `config.path`, in the order of paths.
    #[must_use]
    pub fn examples(&self) -> &[PathBuf] {
        &self.examples
    }

    /// The proof record of each specification, in the order of [`Self::examples`].
    #[must_use]
    pub fn proof_records(&self) -> Vec<ProofRecord> {
        self.examples.iter().map(ProofRecord::new).collect()
    }

    /// Each Rocq proof with a record, in the order of paths. A folder `rocq/` without a record is
    /// none of them.
    #[must_use]
    pub fn rocq_proofs(&self) -> Vec<RocqProof> {
        self.files
            .iter()
            .filter_map(|file| RocqProof::of_record(file, &self.root, self.library.as_deref()))
            .collect()
    }

    /// Each Rocq core receipt file present in the checkout, in the order of paths. Folders that
    /// hold `core.txt` without `core.receipt.md` are skipped.
    #[must_use]
    pub fn core_receipts(&self) -> Vec<CoreReceipt> {
        self.files
            .iter()
            .filter_map(|file| CoreReceipt::of_record(file, &self.root, self.library.as_deref()))
            .collect()
    }

    /// Each Rocq cluster receipt file present in the checkout, in the order of paths. Folders that
    /// hold `core.txt` without `cluster.receipt.md` are skipped.
    #[must_use]
    pub fn cluster_receipts(&self) -> Vec<ClusterReceipt> {
        self.files
            .iter()
            .filter_map(|file| ClusterReceipt::of_record(file, &self.root, self.library.as_deref()))
            .collect()
    }
}
