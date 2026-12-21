// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::GENERATED_FOLDERS;
use crate::utils::files::{
    files_below, read, recorded_hash, remove_empty_dirs, sha256, split_header, write,
};
use crate::utils::rustfmt::rustfmt;
use crate::{CrateWriter, GenError, GeneratedFile, Provenance, PublishReport};

impl CrateWriter {
    /// Writes `files` with their headers to a fresh staging folder in the crate's folder and
    /// formats them from the crate roots, `src/lib.rs`, `src/main.rs` and `tests/mod.rs`;
    /// returns the staging folder.
    ///
    /// # Errors
    /// [`GenError::Io`] or [`GenError::Rustfmt`].
    pub fn stage(
        &self,
        files: &[GeneratedFile],
        provenance: &Provenance,
    ) -> Result<PathBuf, GenError> {
        let staging = self.staging();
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
        for root in ["src/lib.rs", "src/main.rs", "tests/mod.rs"] {
            let root = staging.join(root);
            if root.exists() {
                // rustfmt follows the `mod` declarations of a root into every module file.
                rustfmt(&root, &staging.join("rustfmt.toml"), &self.edition)?;
            }
        }
        Ok(staging)
    }

    /// Moves the files of `staging` into the crate's folder. Each gets a `Content:` line with
    /// the hash of everything below its header. A file whose recorded hash and actual content
    /// both equal the new hash, and whose header differs from the new one only in its time and
    /// its commit, stays as it is, both included; a file edited by hand no longer matches its
    /// hash and is replaced. Generated files the run no longer produces are removed.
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
                && provenance(old_header.iter().copied())
                    .eq(provenance(header.iter().map(String::as_str)))
            {
                report.keep(rel);
                continue;
            }
            let mut out: String = header.iter().map(|l| format!("{l}\n")).collect();
            out.push_str(&format!("{mark} Content:    sha256 {hash}\n\n{body}"));
            write(&dest, &out)?;
            report.write(rel);
        }
        for folder in GENERATED_FOLDERS {
            let folder = self.dir.join(folder);
            for file in files_below(&folder)? {
                if !published.contains(&file) {
                    std::fs::remove_file(&file).map_err(|error| GenError::io(&file, &error))?;
                    report.remove(file.strip_prefix(&self.dir).unwrap_or(&file).to_path_buf());
                }
            }
            remove_empty_dirs(&folder);
        }
        Ok(report)
    }
}

/// [`split_header`] with the header lines owned.
fn split_header_owned(text: &str) -> (Vec<String>, String) {
    let (header, body) = split_header(text);
    (header.into_iter().map(str::to_owned).collect(), body)
}

/// The lines of a header that decide whether a file is written again: all but its time, its
/// commit and its hash.
fn provenance<'h>(header: impl Iterator<Item = &'h str>) -> impl Iterator<Item = &'h str> {
    header.filter(|line| {
        let text = line.trim_start_matches(['/', '#', ' ']);
        !["Generated:", "Commit:", "Content:"]
            .iter()
            .any(|key| text.starts_with(key))
    })
}
