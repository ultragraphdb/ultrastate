// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Discovery and sandbox-clean invocation of pinned `rocq`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::RustGenError;

/// Shared `UltraState` library modules compiled in dependency order.
pub(super) const LIB_ORDER: [&str; 8] = [
    "Ranges.v",
    "Majority.v",
    "Update.v",
    "Tactic.v",
    "Finite.v",
    "Sequences.v",
    "Tables.v",
    "Cluster.v",
];

/// Pinned `rocq` binary and its resolved `rocq/lib` path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RocqTool {
    program: PathBuf,
    version: String,
    library: PathBuf,
}

impl RocqTool {
    /// Locates `rocq`, checks it against `rocq-version`, and resolves `rocq/lib`.
    ///
    /// # Errors
    /// Returns [`RustGenError`] if `rocq-version` or `rocq/lib` cannot be found, `rocq` fails to
    /// run, or its version differs from `rocq-version`.
    pub fn find(
        rocq_folder: &Path,
        root: Option<&Path>,
        library: Option<&Path>,
    ) -> Result<Self, RustGenError> {
        let resolved_root = match root {
            Some(path) => path.to_path_buf(),
            None => find_root(rocq_folder)?,
        };
        let pin_path = resolved_root.join("rocq-version");
        let pinned = std::fs::read_to_string(&pin_path)
            .map_err(|error| RustGenError::at(pin_path.display().to_string(), error.to_string()))?;
        let pinned = pinned.trim();
        let lib_dir = match library {
            Some(path) => path.to_path_buf(),
            None => resolved_root.join("rocq").join("lib"),
        };
        if !lib_dir.is_dir() {
            return Err(RustGenError::at(
                lib_dir.display().to_string(),
                "shared UltraState library directory not found",
            ));
        }
        let program = PathBuf::from("rocq");
        let asked = Command::new(&program)
            .arg("--version")
            .env_remove("ROCQPATH")
            .env_remove("COQPATH")
            .stdin(Stdio::null())
            .output()
            .map_err(|error| RustGenError::at("rocq", error.to_string()))?;
        let stdout = String::from_utf8_lossy(&asked.stdout);
        let mut words = stdout.split_whitespace();
        let given = words
            .by_ref()
            .find(|word| *word == "version")
            .and_then(|_| words.next());
        if !asked.status.success() || given != Some(pinned) {
            let found = given.unwrap_or("none");
            return Err(RustGenError::at(
                "rocq-version",
                format!("rocq is version {found}, and rocq-version pins {pinned}"),
            ));
        }
        Ok(Self {
            program,
            version: pinned.to_owned(),
            library: lib_dir,
        })
    }

    /// The pinned version string (e.g. `"9.3.1"`).
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Path to the `UltraState` library sources (`rocq/lib`).
    #[must_use]
    pub fn library(&self) -> &Path {
        &self.library
    }

    /// Runs `rocq compile` with `ROCQPATH`/`COQPATH` scrubbed and sibling `-Q` paths.
    pub(super) fn compile(
        &self,
        lib_dir: &Path,
        proof_dir: &Path,
        target: &Path,
    ) -> Result<String, RustGenError> {
        let mut cmd = Command::new(&self.program);
        let _cmd = cmd
            .current_dir(proof_dir)
            .args(["compile", "-q", "-w", "-all"])
            .arg("-Q")
            .arg(lib_dir)
            .arg("UltraState")
            .arg("-Q")
            .arg(proof_dir)
            .arg("Proof")
            .arg(target)
            .env_remove("ROCQPATH")
            .env_remove("COQPATH")
            .stdin(Stdio::null());
        let output = cmd
            .output()
            .map_err(|error| RustGenError::at(target.display().to_string(), error.to_string()))?;
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(RustGenError::at(target.display().to_string(), stderr));
        }
        Ok(stdout)
    }
}

fn find_root(start: &Path) -> Result<PathBuf, RustGenError> {
    let abs = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| RustGenError::new(error.to_string()))?
            .join(start)
    };
    for ancestor in abs.ancestors() {
        if ancestor.join("rocq-version").is_file() {
            return Ok(ancestor.to_path_buf());
        }
    }
    Err(RustGenError::at(
        start.display().to_string(),
        "could not locate `rocq-version` in any parent directory",
    ))
}
