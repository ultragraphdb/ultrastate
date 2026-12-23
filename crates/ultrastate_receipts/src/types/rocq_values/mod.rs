// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The values in the checkout of what a Rocq proof's record names.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::types::crate_receipt::Key;
use crate::utils::hash::sha256_of;
use crate::utils::modules::module_file;
use crate::utils::paths::join;
use crate::utils::pins::{rocq_pin, tla_rs_pin};
use crate::{Kind, ReceiptError, RocqProof, RocqSource, SpecPaths, ROCQ};

/// The things that count for the claims of a proof whether or not a claim names them, with their
/// values, and where the files the claims name are found.
#[derive(Clone, Debug)]
pub(crate) struct RocqValues {
    source: RocqSource,
    folder: PathBuf,
    configurations: Option<PathBuf>,
    modules: Vec<PathBuf>,
    shared: BTreeMap<Key, String>,
}

impl RocqValues {
    /// The values for `proof`, the files read now. The shared ones are each library file, the
    /// version of Rocq, the listed axioms and the list of refused errors, and either the version
    /// of tla-rs or, for a specification written in Rocq, its `proof.txt`. An error where the
    /// checkout lacks one of them or `proof`'s files cannot be told apart by name.
    pub(crate) fn read(proof: &RocqProof) -> Result<Self, ReceiptError> {
        proof.check_names()?;
        let (source, folder, root) = (proof.source()?, proof.folder(), proof.root());
        let mut files: Vec<(Key, PathBuf)> = proof
            .library_files()?
            .into_iter()
            .map(|name| ((Kind::Library, name.clone()), proof.library().join(name)))
            .collect();
        for (kind, name) in [
            (Kind::Axioms, RocqProof::AXIOMS),
            (Kind::RefusedErrors, ROCQ),
        ] {
            files.push(((kind, name.to_owned()), root.join(name)));
        }
        let mut shared = BTreeMap::new();
        let _rocq = shared.insert((Kind::Version, "rocq".to_owned()), rocq_pin(root)?);
        let (mut configurations, mut modules) = (None, Vec::new());
        match source {
            RocqSource::Tla => {
                let paths = SpecPaths::read(proof.example())?;
                configurations = Some(paths.config().to_path_buf());
                modules.push(folder.clone());
                modules.extend(paths.library());
                let _tla_rs = shared.insert((Kind::Version, "tla-rs".into()), tla_rs_pin(root)?);
            }
            RocqSource::Rocq => {
                let list = RocqProof::LIST;
                files.push(((Kind::Proof, list.to_owned()), folder.join(list)));
            }
        }
        for (key, file) in files {
            let Some(value) = sha256_of(&file)? else {
                let why = format!("the checkout has no {} `{}`", key.0, key.1);
                return Err(ReceiptError::invalid(why));
            };
            let _new = shared.insert(key, value);
        }
        Ok(Self {
            source,
            folder,
            configurations,
            modules,
            shared,
        })
    }

    /// What the proof is about.
    pub(crate) const fn source(&self) -> RocqSource {
        self.source
    }

    /// The things that count whether or not a claim names them, with their values.
    pub(crate) const fn shared(&self) -> &BTreeMap<Key, String> {
        &self.shared
    }

    /// The value of `key`: a shared one as read, the SHA-256 of a claim's file as it is now;
    /// `None` for a thing the checkout lacks. A module is the first that `rocq/` and the
    /// folders of `config.path` hold, as for a model.
    pub(crate) fn value(&self, key: &Key) -> Result<Option<String>, ReceiptError> {
        if let Some(value) = self.shared.get(key) {
            return Ok(Some(value.clone()));
        }
        let (kind, name) = key;
        let file = match kind {
            Kind::Proof => Some(join(&self.folder, name)),
            Kind::Configuration => self.configurations.as_ref().map(|each| join(each, name)),
            Kind::Module => module_file(name.strip_suffix(".tla").unwrap_or(name), &self.modules)?,
            Kind::Core
            | Kind::Library
            | Kind::Row
            | Kind::Version
            | Kind::Axioms
            | Kind::RefusedErrors => None,
        };
        file.map_or(Ok(None), |file| sha256_of(&file))
    }
}
