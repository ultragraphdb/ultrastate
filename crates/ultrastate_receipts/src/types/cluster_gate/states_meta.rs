// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pre-Rocq directory hygiene, `states.txt` / `sweep.txt` / `States_<k>.v` parsing, and
//! covering-claim cross-checks for `ClusterGate`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::agree_parse::{parse_agree_counts, parse_num};
use crate::types::rocq_gate::Outcome;
use crate::utils::text_files::read_text;
use crate::{CoreConfig, SearchMode};

/// Parsed contents of `states/states.txt` plus the normalized `sweep.txt` summary line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StatesMeta {
    pub(super) search: SearchMode,
    pub(super) states: u64,
    pub(super) files: u64,
    pub(super) per_file: u64,
    pub(super) steps: u64,
    pub(super) conditions: Option<String>,
    pub(super) covered: Vec<(String, String)>,
    pub(super) violated: Vec<String>,
    pub(super) sweep_line: String,
    pub(super) file_counts: Vec<(u64, u64, u64)>,
}

/// Validates `states_dir` before compiling any `States_<k>.v` file in Rocq.
pub(crate) fn verify_states_dir(states_dir: &Path) -> Result<StatesMeta, String> {
    if !states_dir.is_dir() {
        return Err(format!(
            "missing states directory `{}`",
            states_dir.display()
        ));
    }
    let txt = read_text(&states_dir.join("states.txt")).map_err(|e| e.to_string())?;
    let sweep_raw = read_text(&states_dir.join("sweep.txt")).map_err(|e| e.to_string())?;
    let (search, states, files, per_file, steps, conditions, covered, violated) =
        parse_states_txt(&txt)?;
    if !violated.is_empty() {
        return Err(format!(
            "states.txt reports violated property: {}",
            violated.join(", ")
        ));
    }
    let (sweep_line, sweep_count) = parse_sweep_txt(&sweep_raw, search)?;
    if sweep_count != states {
        return Err(format!(
            "sweep.txt count ({sweep_count}) differs from states.txt states ({states})"
        ));
    }
    check_states_dir_entries(states_dir, files)?;
    let counts = read_state_file_counts(states_dir, files)?;
    if counts.sum_states != states {
        return Err(format!(
            "summed States_*.v counts ({}) differ from states.txt states ({states})",
            counts.sum_states
        ));
    }
    if counts.sum_steps != steps {
        return Err(format!(
            "summed States_*.v steps ({}) differ from states.txt steps ({steps})",
            counts.sum_steps
        ));
    }
    Ok(StatesMeta {
        search,
        states,
        files,
        per_file,
        steps,
        conditions,
        covered,
        violated,
        sweep_line,
        file_counts: counts.file_counts,
    })
}

struct StateFileCounts {
    file_counts: Vec<(u64, u64, u64)>,
    sum_states: u64,
    sum_steps: u64,
}

fn read_state_file_counts(states_dir: &Path, files: u64) -> Result<StateFileCounts, String> {
    let mut file_counts = Vec::new();
    let (mut sum_states, mut sum_steps) = (0_u64, 0_u64);
    for idx in 1..=files {
        let fname = format!("States_{idx}.v");
        let src = read_text(&states_dir.join(&fname)).map_err(|e| e.to_string())?;
        let (fs, sp) = parse_agree_counts(&src, &fname)?;
        sum_states = sum_states
            .checked_add(fs)
            .ok_or_else(|| "states count overflow".to_owned())?;
        sum_steps = sum_steps
            .checked_add(sp)
            .ok_or_else(|| "steps count overflow".to_owned())?;
        file_counts.push((idx, fs, sp));
    }
    Ok(StateFileCounts {
        file_counts,
        sum_states,
        sum_steps,
    })
}

/// Cross-checks `states.txt` search mode, `conditions`, and `covered` lines against `core.txt`
/// and the proved covering claims.
pub(crate) fn crosscheck_states_meta(
    meta: &StatesMeta,
    config: &CoreConfig,
    covering_outcomes: &BTreeMap<String, Outcome>,
) -> Result<(), String> {
    let want_search = config
        .search_mode()
        .ok_or_else(|| "core.txt does not declare a cluster".to_owned())?;
    if meta.search != want_search {
        return Err(format!(
            "states.txt search `{:?}` differs from core.txt `{want_search:?}`",
            meta.search
        ));
    }
    match want_search {
        SearchMode::Full => {
            if meta.conditions.is_some() || !meta.covered.is_empty() {
                return Err(
                    "full search states.txt must not name `conditions` or `covered`".to_owned(),
                );
            }
            Ok(())
        }
        SearchMode::Covering => crosscheck_covering(meta, config, covering_outcomes),
    }
}

fn crosscheck_covering(
    meta: &StatesMeta,
    config: &CoreConfig,
    covering_outcomes: &BTreeMap<String, Outcome>,
) -> Result<(), String> {
    if meta.conditions.as_deref() != Some("Next_covers") {
        return Err(format!(
            "covering search states.txt requires `conditions Next_covers`, got `{:?}`",
            meta.conditions.as_deref()
        ));
    }
    for req in [
        "Covers",
        "Covers_refl",
        "Covers_trans",
        "Next_covers",
        "Still",
    ] {
        if !covering_outcomes.get(req).is_some_and(Outcome::holds) {
            return Err(format!(
                "states.txt relies on `{req}`, which was not proved"
            ));
        }
    }
    let declared: BTreeSet<&str> = config.covered().iter().map(String::as_str).collect();
    let mut seen = BTreeSet::new();
    for (prop, lemma) in &meta.covered {
        let want_lemma = format!("{prop}_covered");
        if !declared.contains(prop.as_str()) {
            return Err(format!(
                "states.txt names covered property `{prop}` not declared in core.txt"
            ));
        }
        if lemma != &want_lemma {
            return Err(format!(
                "states.txt maps `{prop}` to `{lemma}`, expected `{want_lemma}`"
            ));
        }
        if !covering_outcomes
            .get(&want_lemma)
            .is_some_and(Outcome::holds)
        {
            return Err(format!(
                "states.txt names `{want_lemma}`, which was not proved"
            ));
        }
        if !seen.insert(prop.as_str()) {
            return Err(format!("states.txt lists covered property `{prop}` twice"));
        }
    }
    for prop in &declared {
        if !seen.contains(prop) {
            return Err(format!(
                "covering search states.txt is missing `covered {prop} {prop}_covered`"
            ));
        }
    }
    Ok(())
}

#[expect(
    clippy::type_complexity,
    reason = "internal return tuple of parsed states.txt directives before assembling StatesMeta"
)]
fn parse_states_txt(
    text: &str,
) -> Result<
    (
        SearchMode,
        u64,
        u64,
        u64,
        u64,
        Option<String>,
        Vec<(String, String)>,
        Vec<String>,
    ),
    String,
> {
    let (mut search, mut states, mut files, mut per_file, mut steps) =
        (None, None, None, None, None);
    let mut conditions = None;
    let mut covered = Vec::new();
    let mut seen_covered = BTreeSet::new();
    let mut violated = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["search", "full"] => set_once(&mut search, SearchMode::Full, "search")?,
            ["search", "covering"] => set_once(&mut search, SearchMode::Covering, "search")?,
            ["states", v] => set_once(&mut states, parse_num(v, "states")?, "states")?,
            ["files", v] => set_once(&mut files, parse_num(v, "files")?, "files")?,
            ["per_file", v] => set_once(&mut per_file, parse_num(v, "per_file")?, "per_file")?,
            ["steps", v] => set_once(&mut steps, parse_num(v, "steps")?, "steps")?,
            ["conditions", v] => set_once(&mut conditions, (*v).to_owned(), "conditions")?,
            ["covered", p, l] => {
                if !seen_covered.insert((*p).to_owned()) {
                    return Err(format!("states.txt lists covered property `{p}` twice"));
                }
                covered.push(((*p).to_owned(), (*l).to_owned()));
            }
            ["violated", p] => violated.push((*p).to_owned()),
            _ => return Err(format!("invalid states.txt line `{line}`")),
        }
    }
    let states_n = require_nonzero(states, "states")?;
    let files_n = require_nonzero(files, "files")?;
    let per_file_n = require_nonzero(per_file, "per_file")?;
    Ok((
        search.ok_or_else(|| "states.txt missing `search`".to_owned())?,
        states_n,
        files_n,
        per_file_n,
        steps.ok_or_else(|| "states.txt missing `steps`".to_owned())?,
        conditions,
        covered,
        violated,
    ))
}

fn require_nonzero(slot: Option<u64>, label: &str) -> Result<u64, String> {
    let val = slot.ok_or_else(|| format!("states.txt missing `{label}`"))?;
    if val == 0 {
        return Err(format!("states.txt `{label}` must be at least 1"));
    }
    Ok(val)
}

fn parse_sweep_txt(raw: &str, search: SearchMode) -> Result<(String, u64), String> {
    let mut non_empty = raw.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(first) = non_empty.next() else {
        return Err("sweep.txt is empty".to_owned());
    };
    for extra in non_empty {
        if let Some(rest) = extra.strip_prefix("violated:") {
            let trimmed = rest.trim();
            if !trimmed.is_empty() && trimmed != "none" {
                return Err(format!("sweep.txt reports violated property: {trimmed}"));
            }
        }
    }
    let kept_tokens: Vec<&str> = first
        .split(',')
        .map(str::trim)
        .filter(|tok| !tok.is_empty() && !tok.starts_with("sec="))
        .collect();
    let line = kept_tokens.join(", ");
    let key = match search {
        SearchMode::Covering => "kept=",
        SearchMode::Full => "states=",
    };
    let count = kept_tokens
        .iter()
        .find_map(|tok| tok.strip_prefix(key))
        .ok_or_else(|| format!("sweep.txt missing `{key}<N>`"))?
        .parse::<u64>()
        .map_err(|_| format!("sweep.txt has invalid `{key}` count"))?;
    Ok((line, count))
}

fn check_states_dir_entries(states_dir: &Path, expected_files: u64) -> Result<(), String> {
    let mut found_indices = BTreeSet::new();
    let mut seen_text = false;
    let mut seen_start = false;
    let entries =
        std::fs::read_dir(states_dir).map_err(|e| format!("{}: {e}", states_dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if meta.is_dir() {
            return Err(format!("unexpected subdirectory `{name}` in states/"));
        }
        if !name.ends_with(".v") {
            continue;
        }
        if !meta.file_type().is_file() {
            return Err(format!("unexpected non-regular file `{name}` in states/"));
        }
        if name == "Text.v" {
            seen_text = true;
            continue;
        }
        if name == "Start.v" {
            seen_start = true;
            continue;
        }
        let idx = parse_states_index(&name, expected_files)?;
        let _i = found_indices.insert(idx);
    }
    if !seen_text {
        return Err("states directory missing `Text.v`".to_owned());
    }
    if !seen_start {
        return Err("states directory missing `Start.v`".to_owned());
    }
    for idx in 1..=expected_files {
        if !found_indices.contains(&idx) {
            return Err(format!("missing `States_{idx}.v` in states/"));
        }
    }
    Ok(())
}

fn parse_states_index(name: &str, expected_files: u64) -> Result<u64, String> {
    let Some(digits) = name
        .strip_prefix("States_")
        .and_then(|s| s.strip_suffix(".v"))
    else {
        return Err(format!("unexpected extra Rocq file `{name}` in states/"));
    };
    if !matches!(digits.bytes().next(), Some(b'1'..=b'9'))
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(format!("invalid States file name `{name}` in states/"));
    }
    let idx = digits
        .parse::<u64>()
        .map_err(|_| format!("invalid States file index `{name}`"))?;
    if idx == 0 || idx > expected_files {
        return Err(format!("unexpected extra States file `{name}` in states/"));
    }
    Ok(idx)
}

fn set_once<T>(slot: &mut Option<T>, val: T, label: &str) -> Result<(), String> {
    if slot.replace(val).is_some() {
        return Err(format!("states.txt declares `{label}` twice"));
    }
    Ok(())
}
