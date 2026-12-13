// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Formatting of the generated code.

use std::path::Path;
use std::process::Command;

use crate::GenError;
use crate::utils::texts::EDITION;

/// Formats `file` and every module file its `mod` declarations reach, in place.
pub(crate) fn rustfmt(file: &Path) -> Result<(), GenError> {
    let output = Command::new("rustfmt")
        .args(["--edition", EDITION])
        .arg(file)
        .output()
        .map_err(|error| GenError::Rustfmt(format!("rustfmt does not run: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(GenError::Rustfmt(format!(
        "rustfmt refused {}: {}",
        file.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}
