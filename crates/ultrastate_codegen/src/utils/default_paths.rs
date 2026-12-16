// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The file `config.path` of a specification that has none.

use std::path::{Path, PathBuf};

use ultrastate_tla::SpecPaths;

use crate::GenError;
use crate::utils::files::{relative, write};

/// Writes the [`SpecPaths`] file of the specification folder `spec`, whose models lie in the
/// folder `config` and whose crates go to `out`, each absolute and without links: beside `spec`,
/// with the folder `lib` in `spec` and the folder `paper` beside it. Returns the file; `None`, and
/// writes nothing, when `out` already has one at or above it, when `spec` itself holds no module,
/// or when `config` or `out` does not lie below the folder that holds `spec`.
///
/// # Errors
/// [`GenError::Load`] when the file at or above `out` cannot be used, and [`GenError::Io`] when
/// the new one cannot be written.
pub(crate) fn write_default_paths(
    spec: &Path,
    config: &Path,
    out: &Path,
) -> Result<Option<PathBuf>, GenError> {
    let Some(folder) = spec.parent() else {
        return Ok(None);
    };
    let below = config.starts_with(folder) && out.starts_with(folder);
    if !below || !holds_a_module(spec) || SpecPaths::find(out)?.is_some() {
        return Ok(None);
    }
    // The file refuses an empty path: its own folder is `.`.
    let from = |to: &Path| match relative(folder, to) {
        path if path.is_empty() => ".".to_owned(),
        path => path,
    };
    let file = folder.join(SpecPaths::FILE);
    let text = format!(
        "# The folders of this specification, each from this file's folder. Programs read them \
         when they\n# run: after a move, edit the line here.\nspec = {}\nconfig = {}\nlib = {}\n\
         paper = paper\nout = {}\n",
        from(spec),
        from(config),
        from(&spec.join("lib")),
        from(out),
    );
    write(&file, &text)?;
    Ok(Some(file))
}

/// Whether a `.tla` file lies in `folder` itself.
fn holds_a_module(folder: &Path) -> bool {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .any(|entry| entry.path().extension().is_some_and(|e| e == "tla"))
}
