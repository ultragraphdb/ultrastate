// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::sync::{Mutex, PoisonError};

use crate::LoadError;

/// The model the process holds, by its configuration's path, once one has loaded.
static HELD: Mutex<Option<String>> = Mutex::new(None);

/// Runs `load` for `model` unless the process holds another model, and holds `model` once
/// `load` succeeds: `tla-rs` orders strings for the whole process, and every sorted set depends
/// on that order. Loading the held model again is allowed, since it sets the same order. Loads
/// run one at a time.
pub(crate) fn load_once<T>(
    model: &str,
    load: impl FnOnce() -> Result<T, LoadError>,
) -> Result<T, LoadError> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(other) = held.as_ref()
        && other != model
    {
        return Err(LoadError::SecondModel {
            held: other.clone(),
            requested: model.to_owned(),
        });
    }
    let loaded = load()?;
    *held = Some(model.to_owned());
    Ok(loaded)
}
