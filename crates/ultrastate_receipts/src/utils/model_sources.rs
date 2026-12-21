// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a receipt or exploration of a model rests on, as the checkout holds it.

use std::path::{Path, PathBuf};

use crate::utils::hash::{core_sha256, sha256_of};
use crate::utils::modules::modules;
use crate::utils::paths::join;
use crate::utils::pins::tla_rs_pin;
use crate::{Key, Kind, ReceiptError, SpecPaths, CHECKS};

/// The value in the checkout of each thing the receipt of the model with this `configuration`
/// must name, in order: the configuration, each module the model reaches, the `core` by its name
/// and folder where given, the version of tla-rs and the list of refused errors; `None` for a
/// thing the checkout lacks. An error when the model's module, a module it reaches or the pin
/// cannot be read.
pub fn model_sources(
    paths: &SpecPaths,
    configuration: &str,
    core: Option<(&str, &Path)>,
    root: &Path,
) -> Result<Vec<(Key, Option<String>)>, ReceiptError> {
    let config = join(paths.config(), configuration);
    let model = with_tla_suffix(&config);
    if !model.is_file() {
        let name = model.file_name().unwrap_or_default().to_string_lossy();
        let why = format!("no module {name} in {}'s folder `config`", SpecPaths::FILE);
        return Err(ReceiptError::invalid(why));
    }
    let mut found = vec![(
        (Kind::Configuration, configuration.to_owned()),
        sha256_of(&config)?,
    )];
    for (module, source) in modules(&model, &paths.library())? {
        found.push(((Kind::Module, format!("{module}.tla")), sha256_of(&source)?));
    }
    if let Some((name, folder)) = core {
        found.push(((Kind::Core, name.to_owned()), core_sha256(folder)?));
    }
    found.push((
        (Kind::Version, "tla-rs".to_owned()),
        Some(tla_rs_pin(root)?),
    ));
    found.push((
        (Kind::RefusedErrors, CHECKS.to_owned()),
        sha256_of(&root.join(CHECKS))?,
    ));
    Ok(found)
}

/// `file` with its last suffix replaced by `.tla`, or `.tla` added where it has none.
fn with_tla_suffix(file: &Path) -> PathBuf {
    file.with_extension("tla")
}
