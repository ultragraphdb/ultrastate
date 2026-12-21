// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod crate_writer_publish;

use std::path::{Path, PathBuf};

use crate::utils::files::{files_below, is_generated};
use crate::utils::texts::EDITION;
use crate::{GenError, GeneratedFile, Provenance, PublishReport};

/// The folders of a crate that hold generated files only, beside its `Cargo.toml`.
const GENERATED_FOLDERS: [&str; 2] = ["src", "tests"];

/// The writer of a generated crate's folder. It formats the crate in a staging folder inside
/// the crate's folder and publishes it file by file:
/// - a file whose recorded hash and content both equal the new hash stays as it is;
/// - a file edited by hand no longer matches its hash and is replaced;
/// - a generated file the run no longer produces is removed;
/// - a `Cargo.toml` or a file under `src/` or `tests/` without the generated header stops the
///   run before anything is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateWriter {
    dir: PathBuf,
    /// The edition to format for.
    edition: String,
}

impl CrateWriter {
    /// The writer of the crate folder `dir`.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
            edition: EDITION.to_owned(),
        }
    }

    /// This writer, of a crate of the edition `edition`; of UltraState's workspace's otherwise.
    #[must_use]
    pub fn with_edition(self, edition: &str) -> Self {
        Self {
            edition: edition.to_owned(),
            ..self
        }
    }

    /// The crate's folder.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Writes `files` with the headers of `provenance`, formatted, and publishes them.
    ///
    /// # Errors
    /// [`GenError::NotGenerated`] before anything is written when the crate's `Cargo.toml` or a
    /// file under `src/` or `tests/` is not generated; [`GenError::Io`] or [`GenError::Rustfmt`] when
    /// writing or formatting fails. The staging folder is removed in every case.
    pub fn write(
        &self,
        files: &[GeneratedFile],
        provenance: &Provenance,
    ) -> Result<PublishReport, GenError> {
        self.check_sources()?;
        let staging = self.staging();
        let report = self
            .stage(files, provenance)
            .and_then(|staged| self.publish(&staged));
        if staging.exists() {
            std::fs::remove_dir_all(&staging).map_err(|error| GenError::io(&staging, &error))?;
        }
        report
    }

    /// Refuses a `Cargo.toml` or a file below `src/` or `tests/` that lacks the generated-code
    /// header: the generator never replaces or deletes a file it did not write.
    ///
    /// # Errors
    /// [`GenError::NotGenerated`] naming the first such file.
    pub fn check_sources(&self) -> Result<(), GenError> {
        let manifest = self.dir.join("Cargo.toml");
        let mut files = if manifest.exists() {
            vec![manifest]
        } else {
            Vec::new()
        };
        for folder in GENERATED_FOLDERS {
            files.extend(files_below(&self.dir.join(folder))?);
        }
        for file in files {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            if !is_generated(&text) {
                return Err(GenError::NotGenerated(file));
            }
        }
        Ok(())
    }

    /// The staging folder inside the crate's folder.
    fn staging(&self) -> PathBuf {
        self.dir.join(".staging")
    }
}
