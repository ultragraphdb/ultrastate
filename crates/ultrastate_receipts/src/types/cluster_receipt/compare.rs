// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Offline comparison of `rocq/cluster.receipt.md` against the checkout.

use std::collections::BTreeMap;

use super::{search_label, ClusterReceipt, PropertyStatus};
use crate::types::core_receipt::crate_build_problems;
use crate::types::crate_receipt::Key;
use crate::types::record::differs;
use crate::{
    ClusterSnapshot, Comparison, CoreConfig, CoreReceipt, ProofList, ReceiptError, Record,
    RocqProof, SearchMode, Status,
};

struct ClusterMeta {
    search: SearchMode,
    crate_name: String,
    instance: String,
    states_kept: u64,
    state_files: u64,
    successors: u64,
    sweep: String,
    conditions: Option<String>,
    properties: Vec<(String, PropertyStatus)>,
}

impl ClusterReceipt {
    /// Compares `rocq/cluster.receipt.md` with the checkout without running Cargo or Rocq.
    ///
    /// Returns `Missing` when the file does not exist, `Edited` when its trailing `Content:`
    /// hash fails, `Stale` when metadata, properties, any sealed input, `<crate>/build.rs` /
    /// `build = ...`, or the sibling `rocq/core.receipt.md` disagrees, and `Current` otherwise.
    pub fn compare(&self) -> Result<Comparison, ReceiptError> {
        let Some(record) = Record::read(&self.file())? else {
            return Ok(Comparison::new(Status::Missing, Vec::new()));
        };
        if let Some(why) = record.edited() {
            let problems = vec![format!("{} was edited: {why}", Self::RECORD)];
            return Ok(Comparison::new(Status::Edited, problems));
        }
        let parsed = (|| {
            let meta = parse_meta(record.text())?;
            let named = parse_named_map(&record)?;
            let snapshot = self.snapshot()?;
            let proof_list = ProofList::read(&self.folder().join(RocqProof::LIST))?;
            Ok::<_, ReceiptError>((meta, named, snapshot, proof_list))
        })();
        let (meta, named, snapshot, proof_list) = match parsed {
            Ok(values) => values,
            Err(error) => return Ok(Comparison::new(Status::Stale, vec![error.to_string()])),
        };
        let mut problems = Vec::new();
        compare_meta(&meta, &snapshot, &proof_list, &mut problems);
        compare_sources(&named, &snapshot, &mut problems);
        problems.extend(crate_build_problems(
            snapshot.crate_folder(),
            snapshot.config().crate_name(),
        )?);
        let sibling = self.core_receipt().compare()?;
        if sibling.status() != Status::Current {
            problems.push(format!(
                "sibling `{}` is {}",
                CoreReceipt::RECORD,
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

    /// Returns a one-line summary of the recorded cluster crate, search mode, and counts.
    pub fn summary(&self) -> Result<String, ReceiptError> {
        let Some(record) = Record::read(&self.file())? else {
            return Err(ReceiptError::invalid(format!(
                "no record {}",
                self.file().display()
            )));
        };
        let meta = parse_meta(record.text())?;
        Ok(format!(
            "cluster `{}` ({}): {} states, {} files, {} successors",
            meta.crate_name,
            search_label(meta.search),
            meta.states_kept,
            meta.state_files,
            meta.successors
        ))
    }
}

fn compare_meta(
    meta: &ClusterMeta,
    snapshot: &ClusterSnapshot,
    proof_list: &ProofList,
    problems: &mut Vec<String>,
) {
    let config = snapshot.config();
    let Some(expected_search) = config.search_mode() else {
        problems.push("core.txt does not declare a cluster".to_owned());
        return;
    };
    if meta.search != expected_search {
        problems.push(format!(
            "Search differs: the receipt names `{}`, core.txt has `{}`",
            search_label(meta.search),
            search_label(expected_search)
        ));
    }
    if meta.crate_name != config.crate_name() {
        problems.push(format!(
            "Crate differs: the receipt names `{}`, core.txt has `{}`",
            meta.crate_name,
            config.crate_name()
        ));
    }
    if meta.instance != config.instance() {
        problems.push(format!(
            "Instance differs: the receipt names `{}`, core.txt has `{}`",
            meta.instance,
            config.instance()
        ));
    }
    if super::sweep_has_sec(&meta.sweep) {
        problems.push("Sweep line contains elapsed wall-time `sec=`".to_owned());
    }
    let want_cond = match expected_search {
        SearchMode::Covering => Some("Next_covers"),
        SearchMode::Full => None,
    };
    if meta.conditions.as_deref() != want_cond {
        problems.push(format!(
            "Conditions differs: the receipt names `{:?}`, expected `{want_cond:?}`",
            meta.conditions.as_deref()
        ));
    }
    compare_properties(&meta.properties, proof_list.properties(), config, problems);
}

fn compare_properties(
    recorded: &[(String, PropertyStatus)],
    expected_names: &[String],
    config: &CoreConfig,
    problems: &mut Vec<String>,
) {
    let got_names: Vec<&str> = recorded.iter().map(|(n, _)| n.as_str()).collect();
    let want_names: Vec<&str> = expected_names.iter().map(String::as_str).collect();
    if got_names != want_names {
        problems.push(format!(
            "Properties differ from proof.txt: receipt has {got_names:?}, proof.txt has {want_names:?}"
        ));
        return;
    }
    let search = config.search_mode();
    for (name, status) in recorded {
        match (search, status) {
            (Some(SearchMode::Full), PropertyStatus::Explored | PropertyStatus::NotExplored) => {}
            (Some(SearchMode::Covering), PropertyStatus::CoveredBy(lemma)) => {
                let want_lemma = format!("{name}_covered");
                if !config.covered().iter().any(|c| c == name) || lemma != &want_lemma {
                    problems.push(format!(
                        "property `{name}` status `{status}` disagrees with core.txt"
                    ));
                }
            }
            (
                Some(SearchMode::Covering),
                PropertyStatus::NotCovered | PropertyStatus::NotExplored,
            ) => {
                if config.covered().iter().any(|c| c == name) {
                    problems.push(format!(
                        "property `{name}` is declared `covered` in core.txt but recorded `{status}`"
                    ));
                }
            }
            (Some(SearchMode::Full), PropertyStatus::CoveredBy(_) | PropertyStatus::NotCovered)
            | (Some(SearchMode::Covering), PropertyStatus::Explored)
            | (None, _) => {
                problems.push(format!(
                    "property `{name}` status `{status}` disagrees with search mode"
                ));
            }
        }
    }
}

fn compare_sources(
    named: &BTreeMap<Key, String>,
    snapshot: &ClusterSnapshot,
    problems: &mut Vec<String>,
) {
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
}

#[derive(Default)]
struct MetaBuilder {
    search: Option<SearchMode>,
    crate_name: Option<String>,
    instance: Option<String>,
    states_kept: Option<u64>,
    state_files: Option<u64>,
    successors: Option<u64>,
    sweep: Option<String>,
    conditions: Option<Option<String>>,
    properties: Vec<(String, PropertyStatus)>,
}

impl MetaBuilder {
    fn handle_result(&mut self, label: &str, value: &str) -> Result<(), ReceiptError> {
        match label {
            "Search" => {
                let mode = match value {
                    "full" => SearchMode::Full,
                    "covering" => SearchMode::Covering,
                    other => {
                        return Err(ReceiptError::invalid(format!(
                            "invalid Search value `{other}` in {}",
                            ClusterReceipt::RECORD
                        )));
                    }
                };
                set_once(&mut self.search, mode, "Search")
            }
            "Crate" => set_once(&mut self.crate_name, value.to_owned(), "Crate"),
            "Instance" => set_once(&mut self.instance, value.to_owned(), "Instance"),
            "StatesKept" => set_once(&mut self.states_kept, parse_u64(value, label)?, label),
            "StateFiles" => set_once(&mut self.state_files, parse_u64(value, label)?, label),
            "Successors" => set_once(&mut self.successors, parse_u64(value, label)?, label),
            "Sweep" => set_once(&mut self.sweep, value.to_owned(), "Sweep"),
            "Conditions" => {
                let cond = (value != "none").then(|| value.to_owned());
                set_once(&mut self.conditions, cond, "Conditions")
            }
            other => Err(ReceiptError::invalid(format!(
                "unknown Result line `{other}` in {}",
                ClusterReceipt::RECORD
            ))),
        }
    }

    fn build(self) -> Result<ClusterMeta, ReceiptError> {
        Ok(ClusterMeta {
            search: require(self.search, "Search")?,
            crate_name: require(self.crate_name, "Crate")?,
            instance: require(self.instance, "Instance")?,
            states_kept: require(self.states_kept, "StatesKept")?,
            state_files: require(self.state_files, "StateFiles")?,
            successors: require(self.successors, "Successors")?,
            sweep: require(self.sweep, "Sweep")?,
            conditions: require(self.conditions, "Conditions")?,
            properties: self.properties,
        })
    }
}

fn parse_meta(text: &str) -> Result<ClusterMeta, ReceiptError> {
    let mut section = "";
    let mut builder = MetaBuilder::default();
    let mut seen_props = std::collections::BTreeSet::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading.trim();
            continue;
        }
        if line.trim().is_empty() || (section != "Result" && section != "Properties") {
            continue;
        }
        let Some((label, value)) = parse_backtick_line(line) else {
            return Err(ReceiptError::invalid(format!(
                "invalid {section} line `{line}` in {}",
                ClusterReceipt::RECORD
            )));
        };
        if section == "Result" {
            builder.handle_result(label, value)?;
        } else {
            if !seen_props.insert(label.to_owned()) {
                return Err(ReceiptError::invalid(format!(
                    "{} lists property `{label}` twice",
                    ClusterReceipt::RECORD
                )));
            }
            builder
                .properties
                .push((label.to_owned(), PropertyStatus::parse(value)?));
        }
    }
    builder.build()
}

fn parse_u64(value: &str, label: &str) -> Result<u64, ReceiptError> {
    value
        .parse::<u64>()
        .map_err(|_| ReceiptError::invalid(format!("invalid {label} count `{value}`")))
}

fn parse_backtick_line(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix("- ")?;
    let (label, rest) = rest.split_once(": `")?;
    let value = rest.strip_suffix('`')?;
    if value.is_empty() || value.contains('`') {
        return None;
    }
    Some((label, value))
}

fn set_once<T>(slot: &mut Option<T>, value: T, label: &str) -> Result<(), ReceiptError> {
    if slot.replace(value).is_some() {
        return Err(ReceiptError::invalid(format!(
            "{} names `{label}` twice",
            ClusterReceipt::RECORD
        )));
    }
    Ok(())
}

fn require<T>(slot: Option<T>, label: &str) -> Result<T, ReceiptError> {
    slot.ok_or_else(|| {
        ReceiptError::invalid(format!("{} is missing `{label}`", ClusterReceipt::RECORD))
    })
}

fn parse_named_map(record: &Record) -> Result<BTreeMap<Key, String>, ReceiptError> {
    let mut named = BTreeMap::new();
    for line in record.named() {
        let key = (line.kind(), line.name().to_owned());
        if named.insert(key.clone(), line.value().to_owned()).is_some() {
            return Err(ReceiptError::invalid(format!(
                "{} names {} `{}` twice",
                ClusterReceipt::RECORD,
                key.0,
                key.1
            )));
        }
    }
    Ok(named)
}
