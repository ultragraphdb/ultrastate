// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The files of a Rocq proof and of the shared library, and the names no two of them may share.

use std::collections::BTreeMap;
use std::path::Path;

use crate::utils::hash::{files_below, posix_relative};
use crate::utils::paths::join;
use crate::utils::text_files::read_text;
use crate::{ReceiptError, RocqProof, RocqSource};

impl RocqProof {
    /// The path in the shared library of each `.v` file below it, in order; an error without the
    /// library's folder.
    pub fn library_files(&self) -> Result<Vec<String>, ReceiptError> {
        let library = self.library();
        if !library.is_dir() {
            let shown = library.display();
            let why = if self.library.is_some() {
                format!("no shared Rocq library: {shown} is no folder")
            } else {
                format!("no shared Rocq library: {shown} is no folder, and no --library names one")
            };
            return Err(ReceiptError::invalid(why));
        }
        files_with(&library, ".v", None)
    }

    /// The path in `rocq/` of each `.v` file below it, in order, excluding `core/` (core hand
    /// proofs verified by `CoreGate`), `cluster/` (`rocq/cluster/hand/` and the root's
    /// `rocq/cluster/` verified by `ClusterGate`), the shared library where it lies there, and the
    /// root's `rocq/step/` (`UltraStep`) when the proof lies at the repository root.
    pub fn proof_files(&self) -> Result<Vec<String>, ReceiptError> {
        let is_root = self.folder() == join(&self.root, Self::FOLDER);
        let mut found = files_with(&self.folder(), ".v", Some(&self.library()))?;
        found.retain(|path| {
            !path.starts_with("core/")
                && !path.starts_with("cluster/")
                && !(is_root && path.starts_with("step/"))
        });
        Ok(found)
    }

    /// An error where `rocq dep` could find another file under a name than the one a record
    /// names: two `.v` files of the proof have one name, or one of them that of a library file.
    /// The files that may prove a lemma, in `hand/` and each `out/attempt<n>/`, share the
    /// lemma's name.
    pub fn check_names(&self) -> Result<(), ReceiptError> {
        let mut known: BTreeMap<String, String> = BTreeMap::new();
        for path in self.library_files()? {
            let _first = known.insert(file_name(&path).to_owned(), format!("the library's {path}"));
        }
        let mut lemmas: BTreeMap<String, String> = BTreeMap::new();
        for path in self.proof_files()? {
            let name = file_name(&path).to_owned();
            let other = if Self::attempt(&path).is_some() {
                let other = known.get(&name).cloned();
                let _former = lemmas.insert(name, path.clone());
                other
            } else {
                let lemma = lemmas.get(&name).cloned();
                known.insert(name, path.clone()).or(lemma)
            };
            if let Some(other) = other {
                let folder = self.folder();
                let why = format!("{}: {path} and {other} have one name", folder.display());
                return Err(ReceiptError::invalid(why));
            }
        }
        Ok(())
    }

    /// The number of the attempt at a lemma that the file at `path` in `rocq/` is: `<n>` directly
    /// in a folder `out/attempt<n>/`, 0 directly in `hand/`; `None` for a file that proves no
    /// lemma.
    pub(crate) fn attempt(path: &str) -> Option<u64> {
        let (folder, _) = path.rsplit_once('/')?;
        if folder == "hand" {
            return Some(0);
        }
        let number = folder.strip_prefix("out/attempt")?;
        let is_number = number.chars().all(|c| c.is_ascii_digit());
        number.parse().ok().filter(|_| is_number)
    }

    /// The source `proof.txt` declares, a TLA+ specification without that file. An error where it
    /// declares the Rocq text and `rocq/` or the `spec/` beside it holds a TLA+ module.
    pub fn source(&self) -> Result<RocqSource, ReceiptError> {
        let list = self.folder().join(Self::LIST);
        if !list.is_file() {
            return Ok(RocqSource::Tla);
        }
        let source = RocqSource::of(&read_text(&list)?);
        if source == RocqSource::Rocq {
            for folder in [self.folder(), join(self.example(), "spec")] {
                if !folder.is_dir() {
                    continue;
                }
                if let Some(module) = files_with(&folder, ".tla", None)?.first() {
                    let (shown, module) = (list.display(), folder.join(module));
                    let module = module.display();
                    let why = format!("{shown} says `source rocq`, but there is {module}");
                    return Err(ReceiptError::invalid(why));
                }
            }
        }
        Ok(source)
    }

    /// Whether `proof.txt` asks for a proof: always for a specification written in Rocq or
    /// without a `proof.txt`, and for a translated one when it names an `invariant`.
    pub(crate) fn has_invariant(&self) -> Result<bool, ReceiptError> {
        if self.source()? == RocqSource::Rocq {
            return Ok(true);
        }
        let list = self.folder().join(Self::LIST);
        if !list.is_file() {
            return Ok(true);
        }
        Ok(has_invariant_line(&read_text(&list)?))
    }
}

/// Whether any line of `text` begins with the word `invariant`.
fn has_invariant_line(text: &str) -> bool {
    text.lines().any(|line| {
        line.split('#')
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .next()
            == Some("invariant")
    })
}

/// The path from `folder` of each file below it whose name ends in `suffix`, in order, without
/// those below `outside`.
fn files_with(
    folder: &Path,
    suffix: &str,
    outside: Option<&Path>,
) -> Result<Vec<String>, ReceiptError> {
    let mut found: Vec<String> = files_below(folder)?
        .iter()
        .filter(|file| !outside.is_some_and(|other| file.starts_with(other)))
        .map(|file| posix_relative(file, folder))
        .filter(|path| path.ends_with(suffix))
        .collect();
    found.sort();
    Ok(found)
}

/// The last part of a path.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
