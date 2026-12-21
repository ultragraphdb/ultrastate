// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Formatting of the generated code.

use std::path::Path;
use std::process::Command;

use crate::GenError;
use crate::utils::files::write;

/// Formats `file` and every module file its `mod` declarations reach, in place, for `edition`, with
/// the generator's own configuration: written to `config`, used, then removed. Every option that may
/// differ between hosts is fixed, so no `rustfmt.toml` of the host or of a folder above the
/// output changes the code.
pub(crate) fn rustfmt(file: &Path, config: &Path, edition: &str) -> Result<(), GenError> {
    let options = format!(
        "edition = \"{edition}\"\nstyle_edition = \"{edition}\"\nnewline_style = \"Unix\"\n"
    );
    write(config, &options)?;
    let output = Command::new("rustfmt")
        .args(["--edition", edition, "--config-path"])
        .arg(config)
        .arg(file)
        .output();
    std::fs::remove_file(config).map_err(|error| GenError::io(config, &error))?;
    let output =
        output.map_err(|error| GenError::Rustfmt(format!("rustfmt does not run: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(GenError::Rustfmt(format!(
        "rustfmt refused {}: {}",
        file.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    )))
}
