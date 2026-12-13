// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::utils::files::{
    files_below, is_generated, read, recorded_hash, remove_empty_dirs, sha256, split_header, write,
};
use crate::utils::rustfmt::rustfmt;
use crate::{GenError, GeneratedFile, Provenance, PublishReport};

/// The writer of a generated crate's folder. It formats the crate in a staging folder inside
/// the crate's folder and publishes it file by file:
/// - a file whose recorded hash and content both equal the new hash stays as it is;
/// - a file edited by hand no longer matches its hash and is replaced;
/// - a generated file the run no longer produces is removed;
/// - a file under `src/` without the generated header stops the run before anything is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateWriter {
    dir: PathBuf,
}

impl CrateWriter {
    /// The writer of the crate folder `dir`.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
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
    /// [`GenError::NotGenerated`] before anything is written when `src/` holds a file the
    /// generator did not write; [`GenError::Io`] or [`GenError::Rustfmt`] when writing or
    /// formatting fails.
    pub fn write(
        &self,
        files: &[GeneratedFile],
        provenance: &Provenance,
    ) -> Result<PublishReport, GenError> {
        self.check_sources()?;
        let staging = self.stage(files, provenance)?;
        let report = self.publish(&staging)?;
        std::fs::remove_dir_all(&staging).map_err(|error| GenError::io(&staging, &error))?;
        Ok(report)
    }

    /// Refuses a file below `src/` that lacks the generated-code header: the generator never
    /// replaces or deletes a file it did not write.
    ///
    /// # Errors
    /// [`GenError::NotGenerated`] naming the first such file.
    pub fn check_sources(&self) -> Result<(), GenError> {
        for file in files_below(&self.dir.join("src"))? {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            if !is_generated(&text) {
                return Err(GenError::NotGenerated(file));
            }
        }
        Ok(())
    }

    /// Writes `files` with their headers to a fresh staging folder in the crate's folder and
    /// formats them; returns the staging folder.
    ///
    /// # Errors
    /// [`GenError::Io`] or [`GenError::Rustfmt`].
    pub fn stage(
        &self,
        files: &[GeneratedFile],
        provenance: &Provenance,
    ) -> Result<PathBuf, GenError> {
        let staging = self.dir.join(".staging");
        if staging.exists() {
            std::fs::remove_dir_all(&staging).map_err(|error| GenError::io(&staging, &error))?;
        }
        for file in files {
            let header = if file.path().extension().is_some_and(|e| e == "toml") {
                provenance.toml_header()
            } else {
                provenance.rust_header()
            };
            write(&staging.join(file.path()), &(header + file.body()))?;
        }
        let lib = staging.join("src/lib.rs");
        if lib.exists() {
            // rustfmt follows the `mod` declarations from lib.rs into every module file.
            rustfmt(&lib)?;
        }
        Ok(staging)
    }

    /// Moves the files of `staging` into the crate's folder. Each gets a `Content:` line with
    /// the hash of everything below its header. A file whose recorded hash and actual content
    /// both equal the new hash stays as it is, header and time included; a file edited by hand
    /// no longer matches its hash and is replaced. Generated files the run no longer produces
    /// are removed.
    ///
    /// # Errors
    /// [`GenError::Io`].
    pub fn publish(&self, staging: &Path) -> Result<PublishReport, GenError> {
        let mut report = PublishReport::new(&self.dir);
        let mut published = HashSet::new();
        for file in files_below(staging)? {
            let rel = file.strip_prefix(staging).unwrap_or(&file).to_path_buf();
            let (header, body) = split_header_owned(&read(&file)?);
            let hash = sha256(&body);
            let mark = if rel.extension().is_some_and(|e| e == "toml") {
                "#"
            } else {
                "//"
            };
            let dest = self.dir.join(&rel);
            let _new = published.insert(dest.clone());
            let old = std::fs::read_to_string(&dest).unwrap_or_default();
            let (old_header, old_body) = split_header(&old);
            if recorded_hash(&old_header).as_deref() == Some(hash.as_str())
                && sha256(&old_body) == hash
            {
                report.keep(rel);
                continue;
            }
            let mut out: String = header.iter().map(|l| format!("{l}\n")).collect();
            out.push_str(&format!("{mark} Content:    sha256 {hash}\n\n{body}"));
            write(&dest, &out)?;
            report.write(rel);
        }
        let src = self.dir.join("src");
        for file in files_below(&src)? {
            if !published.contains(&file) {
                std::fs::remove_file(&file).map_err(|error| GenError::io(&file, &error))?;
                report.remove(file.strip_prefix(&self.dir).unwrap_or(&file).to_path_buf());
            }
        }
        remove_empty_dirs(&src);
        Ok(report)
    }
}

/// [`split_header`] with the header lines owned.
fn split_header_owned(text: &str) -> (Vec<String>, String) {
    let (header, body) = split_header(text);
    (header.into_iter().map(str::to_owned).collect(), body)
}
