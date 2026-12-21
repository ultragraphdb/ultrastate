// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The modules a model reaches, found in folders as tla-rs finds them.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::utils::text_files::read_text;
use crate::utils::tla_scan::{extended, instantiated, module_code};
use crate::ReceiptError;

/// The modules tla-rs holds itself: it takes none of them from a folder.
pub const STANDARD: [&str; 13] = [
    "Bags",
    "FiniteSets",
    "Integers",
    "Json",
    "Naturals",
    "Randomization",
    "RealTime",
    "Reals",
    "Sequences",
    "TLC",
    "TLCExt",
    "Toolbox",
    "_Possible",
];

/// The TLA+ files at or below `path`, in the order tla-rs takes them: depth first, each folder's
/// entries in the order of their names.
pub fn library(path: &Path) -> Result<Vec<PathBuf>, ReceiptError> {
    if path.is_file() {
        let tla = path.extension().is_some_and(|suffix| suffix == "tla");
        return Ok(if tla {
            vec![path.to_path_buf()]
        } else {
            Vec::new()
        });
    }
    if !path.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|error| ReceiptError::io(path, &error))? {
        entries.push(
            entry
                .map_err(|error| ReceiptError::io(path, &error))?
                .path(),
        );
    }
    entries.sort();
    let mut found = Vec::new();
    for entry in entries {
        found.extend(library(&entry)?);
    }
    Ok(found)
}

/// The file of the module `name` in the first of `folders` that holds one, at any depth; `None`
/// without any.
pub fn module_file(name: &str, folders: &[PathBuf]) -> Result<Option<PathBuf>, ReceiptError> {
    for folder in folders {
        let held = library(folder)?
            .into_iter()
            .find(|file| file.file_stem().is_some_and(|stem| stem == name));
        if held.is_some() {
            return Ok(held);
        }
    }
    Ok(None)
}

/// The name of a module file: its file name without `.tla`.
fn stem(file: &Path) -> String {
    file.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The file of each module the module file `root` reaches, itself first, by name, found in
/// `folders`; without the standard modules, which tla-rs holds itself. The others follow in the
/// order they are reached, the modules one module reaches in the order of their names. An error
/// for a module that no folder holds.
pub fn modules(root: &Path, folders: &[PathBuf]) -> Result<Vec<(String, PathBuf)>, ReceiptError> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    let mut waiting = std::collections::VecDeque::from([(stem(root), Some(root.to_path_buf()))]);
    while let Some((name, file)) = waiting.pop_front() {
        if found.iter().any(|(known, _)| *known == name) {
            continue;
        }
        let Some(file) = file else {
            let shown: Vec<String> = folders.iter().map(|f| f.display().to_string()).collect();
            return Err(ReceiptError::invalid(format!(
                "no module {name} in {}",
                shown.join(", ")
            )));
        };
        let code = module_code(&read_text(&file)?);
        found.push((name, file));
        let mut reached: BTreeSet<String> = extended(&code);
        reached.extend(instantiated(&code));
        for other in reached {
            let known =
                STANDARD.contains(&other.as_str()) || found.iter().any(|(each, _)| *each == other);
            if !known {
                let held = module_file(&other, folders)?;
                waiting.push_back((other, held));
            }
        }
    }
    Ok(found)
}
