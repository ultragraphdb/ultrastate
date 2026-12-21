// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The receipt of the conformance gate's scheduled models, `conformance/scheduled.receipt.md`,
//! and whether it is current.
//!
//! It names the pinned version of tla-rs and the list of the errors the gate refuses, and holds
//! an entry for each scheduled row of `conformance/expected.tsv` whose model passed: a section
//! `## <row id>` that names the row, the configuration and each module the model reads. An entry
//! is current when all of these have the values the receipt names.

mod scheduled_receipt_names;
mod scheduled_receipt_table;

use std::path::{Path, PathBuf};

use crate::types::crate_receipt::Key;
use crate::utils::hash::{sha256, sha256_of};
use crate::utils::modules::modules;
use crate::utils::paths::{join, shown};
use crate::utils::pins::tla_rs_pin;
use crate::{Comparison, Kind, ReceiptError, Record, SpecPaths, Status};
use scheduled_receipt_table::{Table, TableRow};

/// A thing an entry names, with its value in the checkout; `None` for one the checkout lacks.
type Value = (Kind, String, Option<String>);

/// The receipt of the scheduled models of the checkout at a root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledReceipt {
    root: PathBuf,
}

/// What the files of the checkout give the receipt to name: what stands above the entries, and
/// for each scheduled row, in the table's order, what its entry names or why that cannot be told.
struct Expected {
    top: Vec<Value>,
    rows: Vec<(String, Result<Vec<Value>, String>)>,
}

impl ScheduledReceipt {
    /// The receipt's path from the root.
    pub const FILE: &'static str = "conformance/scheduled.receipt.md";
    /// The table of the gate's models, from the root.
    pub const TABLE: &'static str = "conformance/expected.tsv";
    /// The list of the errors the conformance gate refuses, from the root.
    pub const GATE: &'static str = "conformance/refused/gate.txt";

    /// The receipt of the checkout at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Whether the receipt is current, and the scheduled rows without a current entry, in the
    /// table's order: every one of them when the receipt is missing or edited, or when the
    /// version of tla-rs or the list of refused errors differs. A receipt with an entry for a
    /// row that is not scheduled is stale too.
    pub fn compare(&self) -> Result<Comparison, ReceiptError> {
        let expected = self.expected()?;
        let every: Vec<String> = expected.rows.iter().map(|(id, _)| id.clone()).collect();
        let Some(record) = Record::read(&self.root.join(Self::FILE))? else {
            let problems = vec![format!("{} does not exist", Self::FILE)];
            return Ok(Comparison::new(Status::Missing, problems).with_stale_rows(every));
        };
        if let Some(why) = record.edited() {
            let problems = vec![format!("{} was edited: {why}", Self::FILE)];
            return Ok(Comparison::new(Status::Edited, problems).with_stale_rows(every));
        }
        let (top, entries) = split(record.text());
        let mut problems = problems_of("", &top, &expected.top);
        let mut stale: Vec<bool> = vec![!problems.is_empty(); every.len()];
        for (at, (id, named)) in expected.rows.iter().enumerate() {
            let found = match (named, entries.iter().find(|(each, _)| each == id)) {
                (Err(why), _) => vec![format!("{id}: {why}")],
                (Ok(_), None) => vec![format!("{id}: no entry")],
                (Ok(now), Some((_, text))) => problems_of(&format!("{id}: "), text, now),
            };
            if !found.is_empty() {
                stale[at] = true;
                problems.extend(found);
            }
        }
        problems.extend(
            entries
                .iter()
                .filter(|(id, _)| !every.contains(id))
                .map(|(id, _)| format!("{id}: an entry, but no scheduled row")),
        );
        let status = if problems.is_empty() {
            Status::Current
        } else {
            Status::Stale
        };
        let stale_rows = every
            .into_iter()
            .zip(stale)
            .filter(|(_, s)| *s)
            .map(|(id, _)| id)
            .collect();
        Ok(Comparison::new(status, problems).with_stale_rows(stale_rows))
    }

    /// What the checkout gives the receipt to name.
    fn expected(&self) -> Result<Expected, ReceiptError> {
        let gate = sha256_of(&self.root.join(Self::GATE))?;
        let top = vec![
            (
                Kind::Version,
                "tla-rs".to_owned(),
                tla_rs_pin(&self.root).ok(),
            ),
            (Kind::RefusedErrors, Self::GATE.to_owned(), gate),
        ];
        let table = Table::read(&self.root.join(Self::TABLE))?;
        let mut rows: Vec<(String, Result<Vec<Value>, String>)> = Vec::new();
        for row in table
            .rows()
            .iter()
            .filter(|row| row.get("tier") == Some("scheduled"))
        {
            let id = row.get("id").unwrap_or_default().to_owned();
            let named = self.named_by(row).map_err(|error| error.to_string());
            match rows.iter_mut().find(|(each, _)| *each == id) {
                Some((_, held)) => *held = named,
                None => rows.push((id, named)),
            }
        }
        Ok(Expected { top, rows })
    }

    /// The folder of the row's model, and the folders its modules resolve from besides. A row
    /// whose folder holds a `config.path` takes them from that file.
    fn folders(&self, row: &TableRow) -> Result<(PathBuf, Vec<PathBuf>), ReceiptError> {
        let folder = join(&self.root, row.get("dir").unwrap_or_default());
        if folder.join(SpecPaths::FILE).is_file() {
            let paths = SpecPaths::read(&folder)?;
            let libraries = vec![paths.spec().to_path_buf(), paths.lib().to_path_buf()];
            return Ok((paths.config().to_path_buf(), libraries));
        }
        let library = row.get("library").unwrap_or_default();
        let libraries = if library == "-" {
            Vec::new()
        } else {
            vec![join(&self.root, library)]
        };
        Ok((folder, libraries))
    }

    /// What the entry of `row` names: the row, the configuration and each module the model
    /// reads. An error when a file of the model is missing.
    fn named_by(&self, row: &TableRow) -> Result<Vec<Value>, ReceiptError> {
        let (model, libraries) = self.folders(row)?;
        let config = join(&model, row.get("config").unwrap_or_default());
        let spec = join(&model, row.get("spec").unwrap_or_default());
        for file in [&config, &spec] {
            if !file.is_file() {
                let why = format!("no file {}", shown(file, &self.root));
                return Err(ReceiptError::invalid(why));
            }
        }
        let mut folders = vec![model];
        folders.extend(libraries);
        let id = row.get("id").unwrap_or_default().to_owned();
        let mut named = vec![
            (Kind::Row, id, Some(sha256(row.line()))),
            (Kind::Configuration, file_name(&config), sha256_of(&config)?),
        ];
        for (_, file) in modules(&spec, &folders)? {
            named.push((Kind::Module, file_name(&file), sha256_of(&file)?));
        }
        Ok(named)
    }
}

/// The file name of `file`.
fn file_name(file: &Path) -> String {
    file.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The text of a receipt above its entries, and each entry's text by the row's id: the entries
/// are the sections `## <id>`, a later one of an id taking the place of an earlier one.
fn split(text: &str) -> (String, Vec<(String, String)>) {
    let mut headings = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.strip_suffix('\n').unwrap_or(line);
        if let Some(id) = bare.strip_prefix("## ").filter(|id| !id.is_empty()) {
            headings.push((at, at + bare.len(), id.to_owned()));
        }
        at += line.len();
    }
    let top = text[..headings.first().map_or(text.len(), |h| h.0)].to_owned();
    let mut entries: Vec<(String, String)> = Vec::new();
    for (index, (_, end, id)) in headings.iter().enumerate() {
        let next = headings.get(index + 1).map_or(text.len(), |h| h.0);
        let body = text[*end..next].to_owned();
        match entries.iter_mut().find(|(each, _)| each == id) {
            Some((_, held)) => *held = body,
            None => entries.push((id.clone(), body)),
        }
    }
    (top, entries)
}

/// One sentence for each difference between what `text`, the part `place` of a receipt, names
/// and `now`, what the checkout gives it to name; none when they are equal.
fn problems_of(place: &str, text: &str, now: &[Value]) -> Vec<String> {
    let named = Record::new(text).named();
    let equal = named.len() == now.len()
        && named.iter().zip(now).all(|(line, (kind, name, value))| {
            line.kind() == *kind && line.name() == name && value.as_deref() == Some(line.value())
        });
    if equal {
        return Vec::new();
    }
    let value_of = |kind: Kind, name: &str| {
        now.iter()
            .rev()
            .find(|(k, n, _)| *k == kind && n == name)
            .and_then(|(_, _, value)| value.clone())
    };
    let mut found = Record::new(text).differences(value_of);
    let keys: Vec<Key> = named
        .iter()
        .map(|line| (line.kind(), line.name().to_owned()))
        .collect();
    found.extend(
        now.iter()
            .filter(|(kind, name, _)| !keys.contains(&(*kind, name.clone())))
            .map(|(kind, name, _)| format!("{kind} `{name}` is not named")),
    );
    if found.is_empty() {
        found.push("what it names is in another order".to_owned());
    }
    found
        .into_iter()
        .map(|problem| format!("{place}{problem}"))
        .collect()
}
