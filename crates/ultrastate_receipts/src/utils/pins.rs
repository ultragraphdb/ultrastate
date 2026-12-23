// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the root pins and lists: the commits of tla-rs and tlapm, the version of Rocq, and the
//! lists of refused errors.

use std::path::Path;

use crate::utils::text_files::read_text;
use crate::ReceiptError;

/// The file in which a root states its pins, one line `<tool> = <commit>` each.
const PINS: &str = "conformance/pins";

/// The file at the root that holds the version of Rocq, on one line.
pub const ROCQ_VERSION: &str = "rocq-version";

/// The tools a root pins.
pub const TOOLS: [&str; 2] = ["tla-rs", "tlapm"];

/// The commit of `tool`, one of [`TOOLS`], that the root pins.
pub fn pin(root: &Path, tool: &str) -> Result<String, ReceiptError> {
    match tool {
        "tla-rs" => tla_rs_pin(root),
        "tlapm" => tlapm_pin(root),
        _ => Err(ReceiptError::invalid(format!(
            "no pin of `{tool}`: {}",
            TOOLS.join(" or ")
        ))),
    }
}

/// The commit of `tool` in the root's `conformance/pins`; `None` without that file, an error
/// unless exactly one of its lines gives one.
fn stated(root: &Path, tool: &str) -> Result<Option<String>, ReceiptError> {
    let file = root.join(PINS);
    if !file.exists() {
        return Ok(None);
    }
    let text = read_text(&file)?;
    let commits: Vec<&str> = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(name, _)| name.trim() == tool)
        .map(|(_, commit)| commit.trim())
        .collect();
    match commits[..] {
        [commit] if is_commit(commit) => Ok(Some(commit.to_owned())),
        [commit] => Err(ReceiptError::invalid(format!(
            "{PINS}: `{commit}` is no commit of {tool}"
        ))),
        _ => Err(ReceiptError::invalid(format!(
            "{PINS} pins {} commits of {tool}, not one",
            commits.len()
        ))),
    }
}

/// Whether `text` is written like a commit: lowercase hexadecimal digits, at least one.
fn is_commit(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// The commit of tla-rs that the root pins: in `conformance/pins` where that file exists, else in
/// `Cargo.toml` as the `rev` of every line `tla-tools-<name> = { … }`, which must all name one
/// commit.
pub fn tla_rs_pin(root: &Path) -> Result<String, ReceiptError> {
    if let Some(commit) = stated(root, "tla-rs")? {
        return Ok(commit);
    }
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

/// The commit of tlapm that the root pins: in `conformance/pins` where that file exists, else in
/// the line `TLAPM_REV = "<hex>"` of `scripts/proof-gate.py`.
pub fn tlapm_pin(root: &Path) -> Result<String, ReceiptError> {
    if let Some(commit) = stated(root, "tlapm")? {
        return Ok(commit);
    }
    let gate = read_text(&root.join("scripts/proof-gate.py")).unwrap_or_default();
    gate.split('\n')
        .find_map(|line| {
            let hex = line.strip_prefix("TLAPM_REV = \"")?.strip_suffix('"')?;
            is_commit(hex).then(|| hex.to_owned())
        })
        .ok_or_else(|| ReceiptError::invalid("scripts/proof-gate.py pins no tlapm"))
}

/// The version of Rocq that the root pins, the one line of its `rocq-version`.
pub fn rocq_pin(root: &Path) -> Result<String, ReceiptError> {
    let text = read_text(&root.join(ROCQ_VERSION))?;
    let version = text.trim();
    let written = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '-');
    if version.is_empty() || !version.chars().all(written) {
        return Err(ReceiptError::invalid(format!(
            "{ROCQ_VERSION} holds no version of Rocq on one line"
        )));
    }
    Ok(version.to_owned())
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
