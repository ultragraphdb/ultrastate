// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Offline comparison of `rocq/core.receipt.md` against the checkout.

use std::collections::BTreeMap;
use std::path::Path;

use super::toml_build::has_manifest_build_key;
use crate::types::crate_receipt::Key;
use crate::types::record::differs;
use crate::utils::text_files::read_text;
use crate::{Comparison, CoreReceipt, ReceiptError, Record, RocqProof, Status};

/// The `## Result` metadata parsed from a `rocq/core.receipt.md`.
struct CoreMeta {
    crate_name: String,
    instance: String,
    cases: u64,
    lemmas: u64,
}

impl CoreReceipt {
    /// Compares `rocq/core.receipt.md` with the checkout without running Rocq or `rustc`.
    ///
    /// Returns `Missing` when the file does not exist, `Edited` when its trailing `Content:`
    /// hash fails, `Stale` when metadata, any sealed input, `<crate>/build.rs` / `build = ...`,
    /// or the sibling `rocq/rocq.receipt.md` disagrees, and `Current` otherwise.
    pub fn compare(&self) -> Result<Comparison, ReceiptError> {
        let Some(record) = Record::read(&self.file())? else {
            return Ok(Comparison::new(Status::Missing, Vec::new()));
        };
        if let Some(why) = record.edited() {
            let problems = vec![format!("{} was edited: {why}", Self::RECORD)];
            return Ok(Comparison::new(Status::Edited, problems));
        }
        let parsed = (|| {
            let meta = parse_result_meta(record.text())?;
            let named = parse_named_map(&record)?;
            let snapshot = self.snapshot()?;
            Ok::<_, ReceiptError>((meta, named, snapshot))
        })();
        let (meta, named, snapshot) = match parsed {
            Ok(values) => values,
            Err(error) => return Ok(Comparison::new(Status::Stale, vec![error.to_string()])),
        };
        let mut problems = Vec::new();
        if meta.crate_name != snapshot.config().crate_name() {
            problems.push(format!(
                "Crate differs: the receipt names `{}`, core.txt has `{}`",
                meta.crate_name,
                snapshot.config().crate_name()
            ));
        }
        if meta.instance != snapshot.config().instance() {
            problems.push(format!(
                "Instance differs: the receipt names `{}`, core.txt has `{}`",
                meta.instance,
                snapshot.config().instance()
            ));
        }
        for (key, now) in snapshot.sources() {
            let (kind, name) = key;
            match named.get(key) {
                None => problems.push(format!("{kind} `{name}` is not named in the record")),
                Some(value) if value != now => problems.push(differs(*kind, name, value, now)),
                Some(_) => {}
            }
        }
        for (kind, name) in named
            .keys()
            .filter(|key| !snapshot.sources().contains_key(*key))
        {
            problems.push(format!("{kind} `{name}` is not in the checkout"));
        }
        problems.extend(crate_build_problems(
            snapshot.crate_folder(),
            snapshot.config().crate_name(),
        )?);
        let sibling = self.rocq_proof().compare()?;
        if sibling.status() != Status::Current {
            problems.push(format!(
                "sibling `{}` is {}",
                RocqProof::RECORD,
                sibling.status()
            ));
        }
        let status = if problems.is_empty() {
            Status::Current
        } else {
            Status::Stale
        };
        Ok(Comparison::new(status, problems))
    }

    /// Returns a one-line summary of the recorded crate, case count, and lemma count.
    pub fn summary(&self) -> Result<String, ReceiptError> {
        let Some(record) = Record::read(&self.file())? else {
            return Err(ReceiptError::invalid(format!(
                "no record {}",
                self.file().display()
            )));
        };
        let meta = parse_result_meta(record.text())?;
        Ok(format!(
            "core `{}`: {} cases, {} lemmas",
            meta.crate_name, meta.cases, meta.lemmas
        ))
    }
}

/// Checks for a root `build.rs` or a `build = ...` key in `Cargo.toml` (closing the
/// `core_sha256` blind spot that hashes only `Cargo.toml`, `src/`, and `tests/`).
pub(crate) fn crate_build_problems(
    crate_folder: &Path,
    crate_name: &str,
) -> Result<Vec<String>, ReceiptError> {
    let mut problems = Vec::new();
    let build_rs = crate_folder.join("build.rs");
    if build_rs.symlink_metadata().is_ok() {
        problems.push(format!(
            "Core `{crate_name}` has unexpected build script `build.rs`"
        ));
    }
    let manifest = crate_folder.join("Cargo.toml");
    if manifest.is_file() && has_manifest_build_key(&read_text(&manifest)?) {
        problems.push(format!(
            "Core `{crate_name}` defines `build = ...` in Cargo.toml (build.rs not allowed)"
        ));
    }
    Ok(problems)
}

/// Parses the four metadata lines in `## Result`.
fn parse_result_meta(text: &str) -> Result<CoreMeta, ReceiptError> {
    let mut in_result = false;
    let mut crate_name = None;
    let mut instance = None;
    let mut cases = None;
    let mut lemmas = None;
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            in_result = heading.trim() == "Result";
            continue;
        }
        if !in_result || line.trim().is_empty() {
            continue;
        }
        let Some((label, value)) = parse_backtick_line(line) else {
            return Err(ReceiptError::invalid(format!(
                "invalid Result line `{line}` in {}",
                CoreReceipt::RECORD
            )));
        };
        match label {
            "Crate" => set_once(&mut crate_name, value.to_owned(), "Crate")?,
            "Instance" => set_once(&mut instance, value.to_owned(), "Instance")?,
            "Cases" => {
                let parsed = value
                    .parse::<u64>()
                    .map_err(|_| ReceiptError::invalid(format!("invalid Cases count `{value}`")))?;
                set_once(&mut cases, parsed, "Cases")?;
            }
            "Lemmas" => {
                let parsed = value.parse::<u64>().map_err(|_| {
                    ReceiptError::invalid(format!("invalid Lemmas count `{value}`"))
                })?;
                set_once(&mut lemmas, parsed, "Lemmas")?;
            }
            other => {
                return Err(ReceiptError::invalid(format!(
                    "unknown Result line `{other}` in {}",
                    CoreReceipt::RECORD
                )));
            }
        }
    }
    Ok(CoreMeta {
        crate_name: crate_name
            .ok_or_else(|| ReceiptError::invalid("core.receipt.md is missing `Crate`"))?,
        instance: instance
            .ok_or_else(|| ReceiptError::invalid("core.receipt.md is missing `Instance`"))?,
        cases: cases.ok_or_else(|| ReceiptError::invalid("core.receipt.md is missing `Cases`"))?,
        lemmas: lemmas
            .ok_or_else(|| ReceiptError::invalid("core.receipt.md is missing `Lemmas`"))?,
    })
}

/// Parses `- <Label>: \`<value>\`` into `(Label, value)`.
fn parse_backtick_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("- ")?;
    let (label, rest) = rest.split_once(": `")?;
    let value = rest.strip_suffix('`')?;
    if value.is_empty() || value.contains('`') {
        return None;
    }
    Some((label, value))
}

/// Sets `slot` if empty, or errors if `label` appears twice.
fn set_once<T>(slot: &mut Option<T>, value: T, label: &str) -> Result<(), ReceiptError> {
    if slot.replace(value).is_some() {
        return Err(ReceiptError::invalid(format!(
            "core.receipt.md names `{label}` twice"
        )));
    }
    Ok(())
}

/// Converts `record.named()` into a map, rejecting duplicate `(Kind, name)` entries.
fn parse_named_map(record: &Record) -> Result<BTreeMap<Key, String>, ReceiptError> {
    let mut named = BTreeMap::new();
    for line in record.named() {
        let key = (line.kind(), line.name().to_owned());
        if named.insert(key.clone(), line.value().to_owned()).is_some() {
            return Err(ReceiptError::invalid(format!(
                "core.receipt.md names {} `{}` twice",
                key.0, key.1
            )));
        }
    }
    Ok(named)
}
