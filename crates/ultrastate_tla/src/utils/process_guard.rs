// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use crate::LoadError;

/// The files a model reads, each with its content.
pub(crate) type Files = Vec<(PathBuf, Vec<u8>)>;

/// The model the process holds, by its configuration's path, and the files it read, once one
/// has loaded.
static HELD: Mutex<Option<(String, Files)>> = Mutex::new(None);

/// Runs `load` for `model`, whose files read as `files`, unless the process holds another model
/// or holds `model` with other files, and holds `model` once `load` succeeds: `tla-rs` orders
/// strings for the whole process, and every sorted set depends on that order. Loading the held
/// model again from the same files is allowed, since it sets the same order. Loads run one at a
/// time.
pub(crate) fn load_once<T>(
    model: &str,
    files: Files,
    load: impl FnOnce() -> Result<T, LoadError>,
) -> Result<T, LoadError> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((other, other_files)) = held.as_ref() {
        if other != model {
            return Err(LoadError::SecondModel {
                held: other.clone(),
                requested: model.to_owned(),
            });
        }
        if *other_files != files {
            return Err(LoadError::Changed(model.to_owned()));
        }
    }
    let loaded = load()?;
    *held = Some((model.to_owned(), files));
    Ok(loaded)
}

/// The configuration `config` and every `.tla` file under the folders `library`, which
/// `tla-rs` resolves modules from, with their content, in path order. A file that cannot be
/// read counts as empty.
pub(crate) fn files_of(config: &Path, library: &[PathBuf]) -> Files {
    let mut paths = vec![config.to_path_buf()];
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
