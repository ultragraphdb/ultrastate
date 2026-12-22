// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a comparison of a translation is computed from.

use std::path::Path;

use crate::types::rocq_gate::ProofList;
use crate::types::rocq_values::RocqValues;
use crate::utils::hash::posix_relative;
use crate::utils::modules::modules;
use crate::utils::paths::join;
use crate::{Kind, NamedLine, ReceiptError, RocqProof, SpecPaths};

impl RocqProof {
    /// What the cases of the comparison are computed from, with the SHA-256 of each as it is now:
    /// `proof.txt`, the configurations it names, and the module of the invariant with every module
    /// it reaches. An error for a proof without a TLA+ specification, and for a file that is
    /// missing or lies where no record can name it.
    pub fn compared_sources(&self) -> Result<Vec<NamedLine>, ReceiptError> {
        let folder = self.folder();
        let list = ProofList::read(&folder.join(Self::LIST))?;
        let Some(module) = list.module() else {
            let why = "the specification is the Rocq text: there is no TLA+ to compare";
            return Err(ReceiptError::invalid(why));
        };
        let paths = SpecPaths::read(self.example())?;
        let mut keys = vec![(Kind::Proof, Self::LIST.to_owned())];
        for name in list.configurations() {
            keys.push(configuration(&folder, paths.config(), name)?);
        }
        let mut folders = vec![folder.clone()];
        folders.extend(paths.library());
        let root = folder.join(format!("{module}.tla"));
        for (name, _) in modules(&root, &folders)? {
            keys.push((Kind::Module, format!("{name}.tla")));
        }
        keys.sort();
        keys.dedup();
        let values = RocqValues::read(self)?;
        let mut found = Vec::new();
        for (kind, name) in keys {
            let Some(value) = values.value(&(kind, name.clone()))? else {
                let why = format!("the checkout has no {kind} `{name}`");
                return Err(ReceiptError::invalid(why));
            };
            found.push(NamedLine::new(kind, name, value));
        }
        Ok(found)
    }
}

/// How a record names the configuration at `name`, a path from the proof's `folder`: as a file of
/// that folder, or as one of the models' folder `config`.
fn configuration(folder: &Path, config: &Path, name: &str) -> Result<(Kind, String), ReceiptError> {
    let file = join(folder, name);
    let file = file
        .canonicalize()
        .map_err(|error| ReceiptError::io(&file, &error))?;
    for (kind, base) in [(Kind::Proof, folder), (Kind::Configuration, config)] {
        let base = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
        if file.starts_with(&base) {
            return Ok((kind, posix_relative(&file, &base)));
        }
    }
    let why = format!("the configuration {name} lies neither in rocq/ nor in the models' folder");
    Err(ReceiptError::invalid(why))
}
