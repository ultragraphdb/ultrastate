// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The record of an example's checked proofs, `proof/proof.receipt.md`, and whether it is
//! current.
//!
//! A record is current when its text has the SHA-256 its last line holds, every file and version
//! it names is that of the checkout, and it names each file of `proof/` that a proof rests on:
//! the list of assumptions and every `.tla` and `.cfg` file. The modules of the specification it
//! names are those the proofs reach outside `proof/` and TLAPS's own library.

use std::path::{Path, PathBuf};

use crate::types::crate_receipt::Key;
use crate::utils::hash::{files_below, posix_relative, sha256_of};
use crate::utils::paths::join;
use crate::utils::pins::{tla_rs_pin, tlapm_pin};
use crate::{Comparison, Kind, NamedLine, ReceiptError, Record, SpecPaths, Status};

/// The list of the errors the proof gate refuses, from the root.
pub const PROOFS: &str = "conformance/refused/proofs.txt";

/// The record of the proofs of one example, by the example's folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofRecord {
    example: PathBuf,
}

impl ProofRecord {
    /// The record's file name in `proof/`.
    pub const RECORD: &'static str = "proof.receipt.md";
    /// The list of the assumptions in `proof/`.
    pub const LIST: &'static str = "assumptions.txt";

    /// The record of the example in the folder `example`, which holds its `config.path`.
    #[must_use]
    pub fn new(example: impl Into<PathBuf>) -> Self {
        Self {
            example: example.into(),
        }
    }

    /// The example's folder.
    #[must_use]
    pub fn example(&self) -> &Path {
        &self.example
    }

    /// The record's file, present or not.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        join(&self.example, format!("proof/{}", Self::RECORD))
    }

    /// The folders that hold the modules of the proofs, in the order tlapm searches them.
    pub fn folders(&self) -> Result<Vec<PathBuf>, ReceiptError> {
        let paths = SpecPaths::read(&self.example)?;
        let proof = join(&self.example, "proof");
        Ok(vec![
            proof,
            paths.spec().to_path_buf(),
            paths.lib().to_path_buf(),
        ])
    }

    /// The file of the module `name` in the first of `folders` that holds it; like tlapm, it
    /// looks in each folder itself and not below it.
    #[must_use]
    pub fn module_file(name: &str, folders: &[PathBuf]) -> Option<PathBuf> {
        folders
            .iter()
            .map(|folder| folder.join(format!("{name}.tla")))
            .find(|file| file.is_file())
    }

    /// The path in `proof/` of each file there that a record names, in order.
    pub fn proof_files(&self) -> Result<Vec<String>, ReceiptError> {
        let folder = join(&self.example, "proof");
        let mut found: Vec<String> = files_below(&folder)?
            .iter()
            .map(|file| posix_relative(file, &folder))
            .filter(|name| name == Self::LIST || name.ends_with(".tla") || name.ends_with(".cfg"))
            .collect();
        found.sort();
        Ok(found)
    }

    /// Each thing a record names, in order, where the proofs reach the specification's
    /// `modules`, by name.
    pub fn dependencies(&self, modules: &[String]) -> Result<Vec<Key>, ReceiptError> {
        let mut found: Vec<Key> = self
            .proof_files()?
            .into_iter()
            .map(|name| (Kind::Proof, name))
            .collect();
        let mut sorted = modules.to_vec();
        sorted.sort();
        found.extend(
            sorted
                .into_iter()
                .map(|name| (Kind::Module, format!("{name}.tla"))),
        );
        found.push((Kind::Version, "tlapm".to_owned()));
        found.push((Kind::Version, "tla-rs".to_owned()));
        found.push((Kind::RefusedErrors, PROOFS.to_owned()));
        Ok(found)
    }

    /// The function that gives the value of a kind and a name in the checkout, `None` for a
    /// thing it lacks; an error when `config.path` or a pin cannot be read.
    fn values(
        &self,
        root: &Path,
    ) -> Result<impl Fn(Kind, &str) -> Result<Option<String>, ReceiptError>, ReceiptError> {
        let folders = self.folders()?;
        let tlapm = tlapm_pin(root)?;
        let tla_rs = tla_rs_pin(root)?;
        let root = root.to_path_buf();
        Ok(move |kind: Kind, name: &str| {
            let file = match kind {
                Kind::Version if name == "tlapm" => return Ok(Some(tlapm.clone())),
                Kind::Version if name == "tla-rs" => return Ok(Some(tla_rs.clone())),
                Kind::Proof => Some(folders[0].join(name)),
                Kind::Module => {
                    Self::module_file(name.strip_suffix(".tla").unwrap_or(name), &folders)
                }
                Kind::RefusedErrors if name == PROOFS => Some(root.join(name)),
                Kind::Configuration
                | Kind::Core
                | Kind::Library
                | Kind::Row
                | Kind::Version
                | Kind::Axioms
                | Kind::RefusedErrors => None,
            };
            file.map_or(Ok(None), |file| sha256_of(&file))
        })
    }

    /// The status of the record and one sentence for each problem: no proof without a `proof/`
    /// folder, unchecked without a record, edited when its text does not have its own SHA-256,
    /// stale when the checkout differs from what it names, else current.
    pub fn compare(&self, root: &Path) -> Result<Comparison, ReceiptError> {
        if !join(&self.example, "proof").is_dir() {
            return Ok(Comparison::new(Status::NoProof, Vec::new()));
        }
        let Some(record) = Record::read(&self.file())? else {
            return Ok(Comparison::new(Status::Unchecked, Vec::new()));
        };
        if let Some(problem) = record.edited() {
            let problems = vec![format!("{} was edited: {problem}", Self::RECORD)];
            return Ok(Comparison::new(Status::Edited, problems));
        }
        let values = match self.values(root) {
            Ok(values) => values,
            Err(error) => return Ok(Comparison::new(Status::Stale, vec![error.to_string()])),
        };
        let mut failed = None;
        let mut problems = record.differences(|kind, name| {
            values(kind, name).unwrap_or_else(|error| {
                if failed.is_none() {
                    failed = Some(error);
                }
                None
            })
        });
        if let Some(error) = failed {
            return Err(error);
        }
        let named: Vec<Key> = record
            .named()
            .iter()
            .map(|line| (line.kind(), line.name().to_owned()))
            .collect();
        problems.extend(
            self.dependencies(&[])?
                .into_iter()
                .filter(|key| !named.contains(key))
                .map(|(kind, name)| format!("{kind} `{name}` is not named in the record")),
        );
        let status = if problems.is_empty() {
            Status::Current
        } else {
            Status::Stale
        };
        Ok(Comparison::new(status, problems))
    }

    /// What the proofs depend on, as the record names it, with the values of the checkout, where
    /// the proofs reach the specification's `modules`; an error for a thing the checkout lacks.
    pub fn sources(&self, modules: &[String], root: &Path) -> Result<Vec<NamedLine>, ReceiptError> {
        let values = self.values(root)?;
        let mut found = Vec::new();
        for (kind, name) in self.dependencies(modules)? {
            let Some(value) = values(kind, &name)? else {
                let why = format!("the checkout has no {kind} `{name}`");
                return Err(ReceiptError::invalid(why));
            };
            found.push(NamedLine::new(kind, name, value));
        }
        Ok(found)
    }
}
