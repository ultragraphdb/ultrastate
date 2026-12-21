// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The named lines a record would hold, as the checkout gives them.

use std::path::Path;

use crate::utils::model_sources::model_sources;
use crate::{NamedLine, ReceiptError, SpecPaths};

/// The named lines of a receipt or exploration of the model `configuration` of `example`, one a
/// line, with the core where given; an error naming each thing the checkout lacks.
pub fn names_of_model(
    root: &Path,
    example: &Path,
    configuration: &str,
    core: Option<&(String, std::path::PathBuf)>,
) -> Result<String, ReceiptError> {
    let paths = SpecPaths::read(example)?;
    let core = core.map(|(name, folder)| (name.as_str(), folder.as_path()));
    let found = model_sources(&paths, configuration, core, root)?;
    let missing: Vec<&str> = found
        .iter()
        .filter(|(_, value)| value.is_none())
        .map(|((_, name), _)| name.as_str())
        .collect();
    if !missing.is_empty() {
        let why = format!("the checkout has no {}", missing.join(", "));
        return Err(ReceiptError::invalid(why));
    }
    Ok(found
        .into_iter()
        .filter_map(|((kind, name), value)| value.map(|value| NamedLine::new(kind, name, value)))
        .map(|line| format!("{line}\n"))
        .collect())
}
