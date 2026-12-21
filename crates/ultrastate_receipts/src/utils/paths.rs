// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Paths joined and walked as the records' comparison names them.

use std::path::{Path, PathBuf};

use crate::ReceiptError;

/// `base` joined with `relative`, without `.` parts or repeated separators; `..` stays.
#[must_use]
pub fn join(base: &Path, relative: impl AsRef<Path>) -> PathBuf {
    base.join(relative).components().collect()
}

/// The path of `path` from `root`, or `path` whole when it is not below `root`.
#[must_use]
pub fn shown(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// Every file below `root`, outside the folders named `target` and those whose name starts with
/// a dot, which hold build output and tools' state rather than a specification or a record.
pub fn repository_files(root: &Path) -> Result<Vec<PathBuf>, ReceiptError> {
    let mut found = Vec::new();
    let mut waiting = vec![root.to_path_buf()];
    while let Some(next) = waiting.pop() {
        let entries = std::fs::read_dir(&next).map_err(|error| ReceiptError::io(&next, &error))?;
        for entry in entries {
            let path = entry
                .map_err(|error| ReceiptError::io(&next, &error))?
                .path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if path.is_dir() {
                if name != "target" && !name.starts_with('.') && !path.is_symlink() {
                    waiting.push(path);
                }
            } else if path.is_file() {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}
