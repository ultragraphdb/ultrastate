// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The SHA-256 of bytes, of a file and of a generated crate's core.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::utils::text_files::read_text;
use crate::ReceiptError;

/// The SHA-256 of `bytes`, in lowercase hexadecimal.
#[must_use]
pub fn sha256(bytes: impl AsRef<[u8]>) -> String {
    Sha256::digest(bytes.as_ref())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The SHA-256 of the file's bytes, as `shasum -a 256` gives it; `None` without the file.
pub fn sha256_of(file: &Path) -> Result<Option<String>, ReceiptError> {
    if !file.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(file).map_err(|error| ReceiptError::io(file, &error))?;
    Ok(Some(sha256(bytes)))
}

/// Whether a line of a generated file is a line of its header's comment.
#[must_use]
pub fn is_comment(line: &str) -> bool {
    line == "//" || line == "#" || line.starts_with("// ") || line.starts_with("# ")
}

/// The code of a generated file below its header, which is the leading comment lines and the
/// blank lines after them; it ends in one line break.
#[must_use]
pub fn code_of(text: &str) -> String {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        let _last = lines.pop();
    }
    let comments = lines.iter().take_while(|line| is_comment(line)).count();
    let blanks = lines[comments..]
        .iter()
        .take_while(|line| line.is_empty())
        .count();
    let mut code = lines[comments + blanks..].join("\n");
    code.push('\n');
    code
}

/// The SHA-256 of the generated crate in `crate_folder`: of one line `<sha256>  <path>` for
/// `Cargo.toml` and each file below `src/` and `tests/`, in the order of the paths, each hash
/// over the code below the file's header. `None` without `Cargo.toml`.
pub fn core_sha256(crate_folder: &Path) -> Result<Option<String>, ReceiptError> {
    if !crate_folder.join("Cargo.toml").is_file() {
        return Ok(None);
    }
    let mut files = vec![("Cargo.toml".to_owned(), crate_folder.join("Cargo.toml"))];
    for folder in ["src", "tests"] {
        for file in files_below(&crate_folder.join(folder))? {
            files.push((posix_relative(&file, crate_folder), file));
        }
    }
    files.sort();
    let mut lines = String::new();
    for (path, file) in &files {
        lines.push_str(&format!("{}  {path}\n", sha256(code_of(&read_text(file)?))));
    }
    Ok(Some(sha256(lines)))
}

/// Every file below `folder`, at any depth, in no particular order; none without the folder. A
/// link to a folder is not followed.
pub fn files_below(folder: &Path) -> Result<Vec<PathBuf>, ReceiptError> {
    let mut found = Vec::new();
    let mut waiting = vec![folder.to_path_buf()];
    while let Some(next) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&next) else {
            continue;
        };
        for entry in entries {
            let path = entry
                .map_err(|error| ReceiptError::io(&next, &error))?
                .path();
            if path.is_symlink() && path.is_dir() {
                continue;
            }
            if path.is_dir() {
                waiting.push(path);
            } else if path.is_file() {
                found.push(path);
            }
        }
    }
    Ok(found)
}

/// The path of `file` below `base`, with `/` between its parts.
#[must_use]
pub fn posix_relative(file: &Path, base: &Path) -> String {
    let relative = file.strip_prefix(base).unwrap_or(file);
    relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}
