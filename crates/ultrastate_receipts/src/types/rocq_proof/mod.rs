// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A Rocq proof, in the folder `rocq/` beside a specification's `spec/`, and whether its record
//! `rocq/rocq.receipt.md` is current.
//!
//! A record is current when its text has the SHA-256 its last line holds, every file and version
//! it names is that of the checkout, it names each file of the shared library, and it holds the
//! comparison with the TLA+ specification, unless the specification is the Rocq text.

mod rocq_proof_compare;
mod rocq_proof_compared;
mod rocq_proof_files;

use std::path::{Path, PathBuf};

use crate::utils::paths::join;

/// The list of the errors the Rocq gate refuses, from the root.
pub const ROCQ: &str = "conformance/refused/rocq.txt";

/// The Rocq proof of one specification, by the folder that holds its `rocq/`, with the root of
/// its checkout and the library it shares with the other proofs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RocqProof {
    example: PathBuf,
    root: PathBuf,
    library: Option<PathBuf>,
}

impl RocqProof {
    /// The name of the proof's folder.
    pub const FOLDER: &'static str = "rocq";
    /// The record's file name in the proof's folder.
    pub const RECORD: &'static str = "rocq.receipt.md";
    /// The file of the proof's folder that names the invariant, the properties, the
    /// configurations to compare at and the source.
    pub const LIST: &'static str = "proof.txt";
    /// The file of the proof's folder that shows, where the specification is written in Rocq, that
    /// its assumptions can hold and that it takes a step.
    pub const WITNESS: &'static str = "Witness.v";
    /// The folder of the shared library, from the root, where none is given.
    pub const LIBRARY: &'static str = "rocq/lib";
    /// The list of the axioms a proof may rest on, from the root.
    pub const AXIOMS: &'static str = "rocq-axioms.txt";

    /// The proof in the folder `example`, in the checkout at `root`, over the shared library in
    /// the folder `library`, or in the root's `rocq/lib` without one.
    #[must_use]
    pub fn new(example: impl Into<PathBuf>, root: &Path, library: Option<&Path>) -> Self {
        Self {
            example: example.into(),
            root: root.to_path_buf(),
            library: library.map(|folder| folder.canonicalize().unwrap_or(folder.to_path_buf())),
        }
    }

    /// The proof whose record is `file`; `None` for a file that is not named as one.
    #[must_use]
    pub fn of_record(file: &Path, root: &Path, library: Option<&Path>) -> Option<Self> {
        let folder = file.parent()?;
        let named = file.file_name()? == Self::RECORD && folder.file_name()? == Self::FOLDER;
        named.then(|| Self::new(folder.parent().unwrap_or(root), root, library))
    }

    /// The folder that holds the proof's `rocq/`.
    #[must_use]
    pub fn example(&self) -> &Path {
        &self.example
    }

    /// The root of the checkout.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The proof's folder `rocq/`, present or not.
    #[must_use]
    pub fn folder(&self) -> PathBuf {
        join(&self.example, Self::FOLDER)
    }

    /// The record's file, present or not.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        self.folder().join(Self::RECORD)
    }

    /// The folder of the shared library, present or not.
    #[must_use]
    pub fn library(&self) -> PathBuf {
        match &self.library {
            Some(library) => library.clone(),
            None => join(&self.root, Self::LIBRARY),
        }
    }
}
