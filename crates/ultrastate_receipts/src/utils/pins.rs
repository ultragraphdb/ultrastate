// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the root pins and lists: the commits of tla-rs and tlapm, and the lists of refused errors.

use std::path::Path;

use crate::utils::text_files::read_text;
use crate::ReceiptError;

/// The commit of tla-rs that the root's `Cargo.toml` pins: the `rev` of every line
/// `tla-tools-<name> = { … }`, which must all name one commit.
pub fn tla_rs_pin(root: &Path) -> Result<String, ReceiptError> {
    let cargo = read_text(&root.join("Cargo.toml")).unwrap_or_default();
    let mut pins: Vec<String> = cargo.split('\n').filter_map(tla_rs_rev).collect();
    pins.sort();
    pins.dedup();
    match <[String; 1]>::try_from(pins) {
        Ok([pin]) => Ok(pin),
        Err(pins) => Err(ReceiptError::invalid(format!(
            "Cargo.toml pins {} commits of tla-rs, not one",
            pins.len()
        ))),
    }
}

/// The `rev` of a line `tla-tools-<name> = { … rev = "<hex>" … }`: the last one before the
/// table's `}` or the line's end.
fn tla_rs_rev(line: &str) -> Option<String> {
    let rest = line.strip_prefix("tla-tools-")?;
    let name = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .count();
    if name == 0 {
        return None;
    }
    let table = rest[name..].strip_prefix(" = {")?;
    let table = &table[..table.find('}').unwrap_or(table.len())];
    let mut found = None;
    for (at, _) in table.match_indices("rev = \"") {
        let bounded = table[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let value = &table[at + 7..];
        let hex = value
            .chars()
            .take_while(|c| matches!(c, '0'..='9' | 'a'..='f'))
            .count();
        if bounded && hex > 0 && value[hex..].starts_with('"') {
            found = Some(value[..hex].to_owned());
        }
    }
    found
}

/// The commit of tlapm that the root's `scripts/proof-gate.py` pins in its line
/// `TLAPM_REV = "<hex>"`.
pub fn tlapm_pin(root: &Path) -> Result<String, ReceiptError> {
    let gate = read_text(&root.join("scripts/proof-gate.py")).unwrap_or_default();
    gate.split('\n')
        .find_map(|line| {
            let hex = line.strip_prefix("TLAPM_REV = \"")?.strip_suffix('"')?;
            let valid = !hex.is_empty() && hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
            valid.then(|| hex.to_owned())
        })
        .ok_or_else(|| ReceiptError::invalid("scripts/proof-gate.py pins no tlapm"))
}

/// The lines of a list of refused errors, each as its tab-separated fields; blank lines and
/// lines that start with `#` left out.
pub fn refused(list: &Path) -> Result<Vec<Vec<String>>, ReceiptError> {
    Ok(read_text(list)?
        .split('\n')
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect())
}
