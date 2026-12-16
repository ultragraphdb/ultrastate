// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Files of a generated crate: walking, headers and content hashes.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::GenError;
use crate::utils::texts::GENERATED_MARK;

/// Every file below `dir`, depth first; none if `dir` does not exist.
pub(crate) fn files_below(dir: &Path) -> Result<Vec<PathBuf>, GenError> {
    let mut files = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(files);
    };
    for entry in entries {
        let path = entry.map_err(|error| GenError::io(dir, &error))?.path();
        if path.is_dir() {
            files.extend(files_below(&path)?);
        } else {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Removes the directories below `dir` that a removal left empty, deepest first.
pub(crate) fn remove_empty_dirs(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            remove_empty_dirs(&path);
            // Fails, and changes nothing, unless the directory is empty.
            let _ignored = std::fs::remove_dir(&path);
        }
    }
}

/// Whether `text` begins with the generated-code header.
pub(crate) fn is_generated(text: &str) -> bool {
    text.lines()
        .take(15)
        .any(|line| line.contains(GENERATED_MARK))
}

/// `text` split into its header (the leading comment lines, `//` in Rust and `#` in TOML) and
/// the rest, without the blank lines between them.
pub(crate) fn split_header(text: &str) -> (Vec<&str>, String) {
    let comment = |l: &str| l == "//" || l.starts_with("// ") || l == "#" || l.starts_with("# ");
    let header: Vec<&str> = text.lines().take_while(|l| comment(l)).collect();
    let body: Vec<&str> = text
        .lines()
        .skip(header.len())
        .skip_while(|l| l.is_empty())
        .collect();
    (header, body.join("\n") + "\n")
}

/// The SHA-256 of one line `<sha256>  <file name>` for each of `files`, in the order of the
/// names.
pub(crate) fn sha256_of_files(files: &[PathBuf]) -> Result<String, GenError> {
    let mut lines = Vec::new();
    for file in files {
        let bytes = std::fs::read(file).map_err(|error| GenError::io(file, &error))?;
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        lines.push((name.into_owned(), sha256(&bytes)));
    }
    lines.sort();
    let lines: String = lines.iter().map(|(n, h)| format!("{h}  {n}\n")).collect();
    Ok(sha256(lines))
}

/// The SHA-256 of `body`, in hexadecimal.
pub(crate) fn sha256(body: impl AsRef<[u8]>) -> String {
    Sha256::digest(body.as_ref())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The hash a file's header records on its `Content:` line.
pub(crate) fn recorded_hash(header: &[&str]) -> Option<String> {
    header.iter().find_map(|line| {
        line.split_once("Content:")
            .map(|(_, hash)| hash.trim().trim_start_matches("sha256").trim().to_owned())
    })
}

/// The path to `to` from the folder `from`, both absolute and without links, with `/` between
/// its parts: `..` for each part of `from` below the parts they share, then the rest of `to`.
pub(crate) fn relative(from: &Path, to: &Path) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let up = from.len().saturating_sub(shared);
    let down = to
        .iter()
        .skip(shared)
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    std::iter::repeat_n("..".to_owned(), up)
        .chain(down)
        .collect::<Vec<_>>()
        .join("/")
}

/// Reads `path` as text.
pub(crate) fn read(path: &Path) -> Result<String, GenError> {
    std::fs::read_to_string(path).map_err(|error| GenError::io(path, &error))
}

/// Writes `text` to `path`, creating its folder.
pub(crate) fn write(path: &Path, text: &str) -> Result<(), GenError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| GenError::io(parent, &error))?;
    }
    std::fs::write(path, text).map_err(|error| GenError::io(path, &error))
}
