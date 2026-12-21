// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The receipt or exploration file of a generated crate, `out/<name>.receipt.md` or
//! `out/<name>.exploration.md`, and whether it is current.
//!
//! A receipt is current when its text has the SHA-256 its last line holds, every thing it names
//! has the value of the checkout, and it names its configuration, each module the model reaches,
//! its core, the version of tla-rs and the list of refused errors. A core that is not committed
//! is not compared.

mod crate_receipt_proof;

use std::path::{Path, PathBuf};

use crate::utils::hash::{core_sha256, sha256_of};
use crate::utils::modules::modules;
use crate::utils::paths::join;
use crate::utils::pins::tla_rs_pin;
use crate::{Comparison, Kind, ReceiptError, Record, SpecPaths, Status};

/// The list of the errors the checks behind a receipt refuse, from the root.
pub const CHECKS: &str = "conformance/refused/checks.txt";

/// A thing a record names, by kind and name.
pub type Key = (Kind, String);

/// The receipt of a generated crate, or the file of a further exploration, by its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateReceipt {
    file: PathBuf,
}

impl CrateReceipt {
    /// What the name of a receipt ends in: a crate's receipt, and an exploration's file.
    pub const KINDS: [&'static str; 2] = [".receipt.md", ".exploration.md"];

    /// The receipt in `file`, present or not.
    #[must_use]
    pub fn new(file: impl Into<PathBuf>) -> Self {
        Self { file: file.into() }
    }

    /// The receipt's file.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The folder of the crate the receipt describes: the receipt's name without its last two
    /// suffixes, present or not.
    #[must_use]
    pub fn crate_folder(&self) -> PathBuf {
        let name = self.file.file_name().unwrap_or_default().to_string_lossy();
        self.file.with_file_name(without_two_suffixes(&name))
    }

    /// Whether the checkout holds the crate the receipt describes.
    #[must_use]
    pub fn committed(&self) -> bool {
        self.crate_folder().join("Cargo.toml").is_file()
    }

    /// The value in the checkout of each thing the receipt of a model with this `configuration`
    /// must name, in order; `None` for a thing the checkout lacks. An error when a module, the
    /// pin or `config.path` cannot be read.
    pub fn checkout(
        &self,
        configuration: &str,
        root: &Path,
    ) -> Result<Vec<(Key, Option<String>)>, ReceiptError> {
        let Some(paths) = SpecPaths::find(&self.file)? else {
            return Err(ReceiptError::invalid(format!(
                "no {} at or above it",
                SpecPaths::FILE
            )));
        };
        let config = join(paths.config(), configuration);
        let model = with_tla_suffix(&config);
        if !model.is_file() {
            let name = model.file_name().unwrap_or_default().to_string_lossy();
            return Err(ReceiptError::invalid(format!(
                "no module {name} in {}'s folder `config`",
                SpecPaths::FILE
            )));
        }
        let mut found = vec![(
            (Kind::Configuration, configuration.to_owned()),
            sha256_of(&config)?,
        )];
        for (module, source) in modules(&model, &paths.library())? {
            found.push(((Kind::Module, format!("{module}.tla")), sha256_of(&source)?));
        }
        let crate_folder = self.crate_folder();
        let name = crate_folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        found.push(((Kind::Core, name.into_owned()), core_sha256(&crate_folder)?));
        found.push((
            (Kind::Version, "tla-rs".to_owned()),
            Some(tla_rs_pin(root)?),
        ));
        let checks = sha256_of(&root.join(CHECKS))?;
        found.push(((Kind::RefusedErrors, CHECKS.to_owned()), checks));
        Ok(found)
    }

    /// The status of the receipt and one sentence for each problem: missing without the file,
    /// edited when its text does not have its own SHA-256, whatever else it names, stale when
    /// the checkout differs from what it names, else current.
    pub fn compare(&self, root: &Path) -> Result<Comparison, ReceiptError> {
        let Some(record) = Record::read(&self.file)? else {
            return Ok(Comparison::new(Status::Missing, Vec::new()));
        };
        if let Some(problem) = record.edited() {
            let problems = vec![format!("it was edited: {problem}")];
            return Ok(Comparison::new(Status::Edited, problems));
        }
        let values = values_of(&record);
        let mut configurations: Vec<&str> = values
            .iter()
            .filter(|((kind, _), _)| *kind == Kind::Configuration)
            .map(|((_, name), _)| name.as_str())
            .collect();
        configurations.sort_unstable();
        let [configuration] = configurations[..] else {
            let count = configurations.len();
            let problems = vec![format!("it names {count} configurations, not one")];
            return Ok(Comparison::new(Status::Stale, problems));
        };
        let mut found = match self.checkout(configuration, root) {
            Ok(found) => found,
            Err(error) => return Ok(Comparison::new(Status::Stale, vec![error.to_string()])),
        };
        let lookup = |list: &[(Key, Option<String>)], key: &Key| {
            list.iter()
                .find(|(each, _)| each == key)
                .map(|(_, v)| v.clone())
        };
        let mut problems: Vec<String> = found
            .iter()
            .filter(|(key, _)| !values.iter().any(|(each, _)| each == key))
            .map(|((kind, name), _)| format!("it names no {kind} `{name}`"))
            .collect();
        problems.extend(
            values
                .iter()
                .filter(|(key, _)| lookup(&found, key).is_none())
                .map(|((kind, name), _)| {
                    format!("it names {kind} `{name}`, on which the crate does not rest")
                }),
        );
        self.stand_in_core(&values, &mut found);
        problems.extend(record.differences(|kind, name| {
            let key = (kind, name.to_owned());
            match lookup(&found, &key) {
                Some(value) => value,
                None => lookup_value(&values, &key),
            }
        }));
        let status = if problems.is_empty() {
            Status::Current
        } else {
            Status::Stale
        };
        Ok(Comparison::new(status, problems))
    }

    /// Without a committed crate, makes the core value the receipt names stand for that of the
    /// checkout.
    fn stand_in_core(&self, values: &[(Key, String)], found: &mut [(Key, Option<String>)]) {
        if self.committed() {
            return;
        }
        let crate_folder = self.crate_folder();
        let name = crate_folder
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let core = (Kind::Core, name.into_owned());
        let named = values
            .iter()
            .find(|(key, _)| *key == core)
            .map(|(_, v)| v.clone());
        for (key, value) in found {
            if *key == core {
                value.clone_from(&named);
            }
        }
    }
}

/// What a record names, each thing once with the value of its last line, in the order of its
/// first line.
pub(crate) fn values_of(record: &Record) -> Vec<(Key, String)> {
    let mut values: Vec<(Key, String)> = Vec::new();
    for line in record.named() {
        let key = (line.kind(), line.name().to_owned());
        match values.iter_mut().find(|(each, _)| *each == key) {
            Some((_, value)) => line.value().clone_into(value),
            None => values.push((key, line.value().to_owned())),
        }
    }
    values
}

/// The value `values` holds for `key`.
fn lookup_value(values: &[(Key, String)], key: &Key) -> Option<String> {
    values
        .iter()
        .find(|(each, _)| each == key)
        .map(|(_, value)| value.clone())
}

/// `name` without its last two suffixes, as Python's `PurePath.suffixes` counts them.
fn without_two_suffixes(name: &str) -> String {
    if name.ends_with('.') {
        return name.to_owned();
    }
    let bare = name.trim_start_matches('.');
    let suffixes: Vec<&str> = bare.split('.').skip(1).collect();
    let cut: usize = suffixes
        .iter()
        .rev()
        .take(2)
        .map(|each| each.len() + 1)
        .sum();
    name[..name.len() - cut].to_owned()
}

/// `file` with its last suffix replaced by `.tla`, or `.tla` added where it has none.
fn with_tla_suffix(file: &Path) -> PathBuf {
    file.with_extension("tla")
}
