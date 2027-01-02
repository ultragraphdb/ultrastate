// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The gate that proves Rocq lemmas and records them.
//!
//! [`RocqGate`] decides the claims of a proof: each lemma, the theorem and, for a translated
//! specification, the comparison with TLA+. What the record knows is skipped, and where it knows
//! every claim asked for, no program starts. Otherwise the files are copied into the build folder,
//! compiled there in the order `rocq dep` gives, several at a time and each under caps, and the
//! gate states in a file of its own what each claim says. It records a claim as soon as Rocq
//! accepts that file without an unlisted axiom.

mod build_folder;
mod claim;
mod dependencies;
mod outcome;
mod plan;
mod probe;
mod proof_list;
mod proved;
mod rocq_gate_prove;
mod rocq_tool;
mod schedule;
mod self_test;

pub(crate) use build_folder::BuildFolder;
pub use claim::ClaimName;
pub(crate) use dependencies::read as read_deps;
pub use outcome::Outcome;
pub(crate) use probe::{listed as listed_axioms, Verdict};
pub use proof_list::ProofList;
pub use proved::Proved;
pub(crate) use rocq_tool::RocqTool;
pub use self_test::{Case, CASES};

use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::utils::paths::{join, repository_files};
use crate::{Caps, ReceiptError, RocqProof, ROCQ};

/// The list of refused errors with which this gate was built.
const REFUSED: &str = include_str!("../../../../../conformance/refused/rocq.txt");

/// The gate on the Rocq proofs of a checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RocqGate {
    root: PathBuf,
    library: Option<PathBuf>,
    build: PathBuf,
    cases: Option<PathBuf>,
    rocq: OsString,
    jobs: usize,
    caps: Caps,
    only: Vec<String>,
}

impl RocqGate {
    /// The gate on the checkout at `root`: its own library `rocq/lib`, the build folder
    /// `target/rocq`, the program `rocq` of the `PATH`, half the cores, and the caps of
    /// [`Caps::default`].
    #[must_use]
    pub fn new(root: &Path) -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        Self {
            root: root.to_path_buf(),
            library: None,
            build: join(root, "target/rocq"),
            cases: None,
            rocq: "rocq".into(),
            jobs: (cores / 2).max(1),
            caps: Caps::default(),
            only: Vec::new(),
        }
    }

    /// The gate with the shared library in the folder `library`.
    #[must_use]
    pub fn with_library(mut self, library: impl Into<PathBuf>) -> Self {
        self.library = Some(library.into());
        self
    }

    /// The gate that compiles in the folder `build`.
    #[must_use]
    pub fn with_build(mut self, build: impl Into<PathBuf>) -> Self {
        self.build = build.into();
        self
    }

    /// The gate that takes the cases of the comparison from the folder `cases`, instead of the
    /// folder `cases` that the build folder has for each proof.
    #[must_use]
    pub fn with_cases(mut self, cases: impl Into<PathBuf>) -> Self {
        self.cases = Some(cases.into());
        self
    }

    /// The gate that runs the program `rocq`.
    #[must_use]
    pub fn with_rocq(mut self, rocq: impl Into<OsString>) -> Self {
        self.rocq = rocq.into();
        self
    }

    /// The gate that runs `jobs` jobs at a time, each under `caps`.
    #[must_use]
    pub const fn with_jobs(mut self, jobs: usize, caps: Caps) -> Self {
        self.jobs = jobs;
        self.caps = caps;
        self
    }

    /// How many jobs run at a time.
    #[must_use]
    pub const fn jobs(&self) -> usize {
        self.jobs
    }

    /// The gate that decides the claims `only`, and what they require, instead of all: the names
    /// of lemmas, `theorem`, `executable` or `comparison`.
    #[must_use]
    pub fn with_only(mut self, only: Vec<String>) -> Self {
        self.only = only;
        self
    }

    /// Decides the claims of the proof in each of `folders`, or of every proof of the checkout
    /// where none is given, and reports on `out`. Returns the exit status: 0 when every
    /// specification is proved, else 1. An error where the gate could not run: the root's list of
    /// refused errors is not the gate's, Rocq is missing or of another version, or a proof's files
    /// cannot be read.
    pub fn run(&self, folders: &[PathBuf], out: &mut impl Write) -> Result<u8, ReceiptError> {
        self.check_list()?;
        let found;
        let folders = if folders.is_empty() {
            found = self.found()?;
            &found
        } else {
            folders
        };
        let mut status = 0;
        let only_exec = !self.only.is_empty() && self.only.iter().all(|name| name == "executable");
        for folder in folders {
            let proved = self.prove(folder, out)?;
            let ok = if only_exec {
                proved.outcomes().values().all(Outcome::holds)
            } else {
                proved.is_proved()
            };
            status |= u8::from(!ok);
        }
        Ok(status)
    }

    /// An error unless the root lists the refused errors with which this gate was built.
    fn check_list(&self) -> Result<(), ReceiptError> {
        let file = self.root.join(ROCQ);
        let text = std::fs::read(&file).map_err(|error| ReceiptError::io(&file, &error))?;
        if text == REFUSED.as_bytes() {
            return Ok(());
        }
        let why = format!(
            "{} differs from the list this gate was built with",
            file.display()
        );
        Err(ReceiptError::invalid(why))
    }

    /// The folder of each proof of the checkout, outside the gate's own fixtures; an error
    /// without any.
    fn found(&self) -> Result<Vec<PathBuf>, ReceiptError> {
        let fixtures = join(&self.root, self_test::FIXTURES);
        let found: Vec<PathBuf> = repository_files(&self.root)?
            .iter()
            .filter(|file| file.ends_with(join(Path::new(RocqProof::FOLDER), RocqProof::LIST)))
            .filter(|file| !file.starts_with(&fixtures))
            .filter_map(|file| Some(file.parent()?.parent()?.to_path_buf()))
            .collect();
        if found.is_empty() {
            let why = format!("no rocq/proof.txt below {}", self.root.display());
            return Err(ReceiptError::invalid(why));
        }
        Ok(found)
    }
}

/// Writes `text` to `out`, at once.
fn emit(out: &mut impl Write, text: &str) -> Result<(), ReceiptError> {
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .map_err(|error| ReceiptError::io(Path::new("standard output"), &error))
}
