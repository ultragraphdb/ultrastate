// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::RocqError;
use crate::types::generated_file::GeneratedFile;
use crate::types::proof_text::PROOF_TEXT;

/// The folder `out/` of a proof, which holds the generated files and nothing else.
#[derive(Clone, Debug)]
pub struct GeneratedFolder {
    path: PathBuf,
}

impl GeneratedFolder {
    /// The folder `path`, which need not exist.
    ///
    /// # Errors
    /// A folder with a `proof.txt`: files written by hand lie there.
    pub fn new(path: &Path) -> Result<Self, RocqError> {
        if path.join(PROOF_TEXT).exists() {
            let what = format!("{}, a folder of files by hand, as output", path.display());
            return Err(RocqError::new(&what, None));
        }
        Ok(Self {
            path: path.to_owned(),
        })
    }

    /// How the folder differs from `files`: a line for each file that is missing, that has
    /// another text, or that is not among them.
    ///
    /// # Errors
    /// An error of the file system.
    pub fn differences(&self, files: &[GeneratedFile]) -> Result<Vec<String>, RocqError> {
        let mut found = Vec::new();
        for file in files {
            let path = self.path.join(file.path());
            if !path.is_file() {
                found.push(format!("{}: missing", path.display()));
            } else if std::fs::read(&path).map_err(|error| refused(&path, &error))?
                != file.text().as_bytes()
            {
                found.push(format!("{}: not as generated", path.display()));
            }
        }
        for path in self.others(files)? {
            found.push(format!("{}: not generated", path.display()));
        }
        Ok(found)
    }

    /// Writes `files`, and removes the other files ending in `.v`.
    ///
    /// # Errors
    /// An error of the file system.
    pub fn write(&self, files: &[GeneratedFile]) -> Result<(), RocqError> {
        for file in files {
            let path = self.path.join(file.path());
            let folder = path.parent().unwrap_or(&self.path);
            std::fs::create_dir_all(folder)
                .and_then(|()| std::fs::write(&path, file.text()))
                .map_err(|error| refused(&path, &error))?;
        }
        for path in self.others(files)? {
            if path.extension().is_some_and(|end| end == "v") {
                std::fs::remove_file(&path).map_err(|error| refused(&path, &error))?;
            }
        }
        Ok(())
    }

    /// The files in the folder, at any depth, that are not among `files`, in order.
    fn others(&self, files: &[GeneratedFile]) -> Result<BTreeSet<PathBuf>, RocqError> {
        let known: BTreeSet<PathBuf> = files
            .iter()
            .map(|file| self.path.join(file.path()))
            .collect();
        let mut others = BTreeSet::new();
        let mut open = vec![self.path.clone()];
        while let Some(folder) = open.pop() {
            if !folder.is_dir() {
                continue;
            }
            for entry in std::fs::read_dir(&folder).map_err(|error| refused(&folder, &error))? {
                let entry = entry.map_err(|error| refused(&folder, &error))?;
                let kind = entry
                    .file_type()
                    .map_err(|error| refused(&folder, &error))?;
                if kind.is_dir() {
                    open.push(entry.path());
                } else if !known.contains(&entry.path()) {
                    let _new = others.insert(entry.path());
                }
            }
        }
        Ok(others)
    }
}

fn refused(path: &Path, error: &std::io::Error) -> RocqError {
    RocqError::new(&format!("{}: {error}", path.display()), None)
}
