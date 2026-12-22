// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::{LoadError, TlaModel};

/// The files a model reads, each with its content.
pub(crate) type Files = Vec<(PathBuf, Vec<u8>)>;

/// The models the process holds, by the paths of their configurations, with the files they read,
/// once a load has succeeded: one, or several that order strings alike.
static HELD: Mutex<Option<(String, Files, Vec<TlaModel>)>> = Mutex::new(None);

/// The models `model`, whose files read as `files`: clones of the held ones when the process
/// holds `model` with these files, and otherwise what `load` returns, held once it succeeds.
/// `tla-rs` orders strings for the whole process, and every sorted set depends on that order,
/// so the process refuses other models, and `model` once its files have changed. Loads run one
/// at a time.
pub(crate) fn load_once(
    model: &str,
    files: Files,
    load: impl FnOnce() -> Result<Vec<TlaModel>, LoadError>,
) -> Result<Vec<TlaModel>, LoadError> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((other, other_files, loaded)) = held.as_ref() {
        if other != model {
            return Err(LoadError::SecondModel {
                held: other.clone(),
                requested: model.to_owned(),
            });
        }
        if *other_files != files {
            return Err(LoadError::Changed(model.to_owned()));
        }
        return Ok(loaded.clone());
    }
    let loaded = load()?;
    *held = Some((model.to_owned(), files, loaded.clone()));
    Ok(loaded)
}

/// [`load_once`] of the one model that `load` returns.
pub(crate) fn load_one(
    model: &str,
    files: Files,
    load: impl FnOnce() -> Result<TlaModel, LoadError>,
) -> Result<TlaModel, LoadError> {
    let held = load_once(model, files, || Ok(vec![load()?]))?;
    held.into_iter()
        .next()
        .ok_or_else(|| LoadError::Load(format!("no model {model}")))
}

/// The configurations `configs` and every `.tla` file under the folders `library`, which
/// `tla-rs` resolves modules from, with their content, in path order. A file that cannot be
/// read counts as empty.
pub(crate) fn files_of(configs: &[&Path], library: &[PathBuf]) -> Files {
    let mut paths: Vec<PathBuf> = configs.iter().map(|config| config.to_path_buf()).collect();
    for folder in library {
        modules_under(folder, &mut paths);
    }
    paths.sort();
    paths.dedup();
    paths
        .into_iter()
        .map(|path| {
            let content = std::fs::read(&path).unwrap_or_default();
            (path, content)
        })
        .collect()
}

/// Collects the `.tla` files under `path`.
fn modules_under(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            modules_under(&entry.path(), out);
        }
    } else if path.extension().is_some_and(|extension| extension == "tla") {
        out.push(path.to_path_buf());
    }
}
