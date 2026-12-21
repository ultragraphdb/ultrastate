// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Reading files as the records' text, and writing a file whole.

use std::path::Path;

use crate::ReceiptError;

/// The text of a file as a text-mode read gives it: UTF-8, with each `\r\n` and each lone `\r`
/// turned into `\n`. An error for a missing file or one that is not UTF-8.
pub fn read_text(file: &Path) -> Result<String, ReceiptError> {
    let bytes = std::fs::read(file).map_err(|error| ReceiptError::io(file, &error))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| ReceiptError::invalid(format!("{}: not UTF-8", file.display())))?;
    Ok(universal_newlines(&text))
}

/// `text` with each `\r\n` and each lone `\r` turned into `\n`.
#[must_use]
pub fn universal_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

/// The bytes of a record as they are, each byte that is not UTF-8 replaced by U+FFFD; `None`
/// without the file. Line breaks stay as they are, so a changed one changes the record's hash.
pub fn read_record(file: &Path) -> Result<Option<String>, ReceiptError> {
    if !file.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(file).map_err(|error| ReceiptError::io(file, &error))?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// Writes `bytes` to `file`, whole or not at all: to `<file>.partial` first, then renamed.
pub fn write_whole(file: &Path, bytes: &[u8]) -> Result<(), ReceiptError> {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".partial");
    let partial = file.with_file_name(name);
    std::fs::write(&partial, bytes).map_err(|error| ReceiptError::io(&partial, &error))?;
    std::fs::rename(&partial, file).map_err(|error| ReceiptError::io(file, &error))
}
