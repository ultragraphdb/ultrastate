// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parallel Rocq DAG compilation with `.key` caching for `ClusterGate`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::ClusterWorkspace;
use crate::types::rocq_gate::{read_deps, Outcome, RocqTool};
use crate::utils::hash::{sha256, sha256_of};
use crate::{ReceiptError, Runner};

/// Compiles `units` in topological waves via `rocq dep`, optionally caching `.key` stamps.
pub(in crate::types::cluster_gate) fn compile_dag(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    units: &[String],
    texts: &BTreeMap<String, Vec<u8>>,
    cache_keys: bool,
    runner: Runner,
) -> Result<BTreeMap<String, String>, ReceiptError> {
    if units.is_empty() {
        return Ok(BTreeMap::new());
    }
    let dep_job = tool.requirements_with(ws.root(), ws.options(), units);
    let mut dep_out = String::new();
    runner.run(vec![((), dep_job)], |(), report| {
        if !report.succeeded() {
            let text = String::from_utf8_lossy(report.output());
            return Err(ReceiptError::invalid(format!("rocq dep failed: {text}")));
        }
        dep_out = String::from_utf8_lossy(report.output()).into_owned();
        Ok(Vec::new())
    })?;
    let deps = read_deps(&dep_out);
    let unit_set: BTreeSet<String> = units.iter().cloned().collect();
    let mut remaining = unit_set.clone();
    let mut failed: BTreeMap<String, String> = BTreeMap::new();
    while !remaining.is_empty() {
        let wave = ready_wave(&remaining, &unit_set, &deps)?;
        let (jobs, keys) = collect_wave_jobs(
            ws,
            tool,
            &wave,
            texts,
            cache_keys,
            &deps,
            &mut remaining,
            &mut failed,
        )?;
        runner.run(jobs, |unit, report| {
            let text = String::from_utf8_lossy(report.output());
            if let Some(fail) = Outcome::of_failure(report.end(), &text) {
                ws.keep_output(&unit.replace('/', "_"), report.output())?;
                let _f = failed.insert(unit.clone(), fail.to_string());
            } else if let Some(key) = keys.get(&unit) {
                record_unit_built(ws.root(), &unit, key)?;
            }
            let _r = remaining.remove(&unit);
            Ok(Vec::new())
        })?;
    }
    Ok(failed)
}

type WaveJobs = (Vec<(String, crate::Job)>, BTreeMap<String, String>);

#[expect(
    clippy::too_many_arguments,
    reason = "filters ready wave for failed dependencies and valid .key cache entries"
)]
fn collect_wave_jobs(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    wave: &[String],
    texts: &BTreeMap<String, Vec<u8>>,
    cache_keys: bool,
    deps: &BTreeMap<String, BTreeSet<String>>,
    remaining: &mut BTreeSet<String>,
    failed: &mut BTreeMap<String, String>,
) -> Result<WaveJobs, ReceiptError> {
    let mut jobs = Vec::new();
    let mut keys = BTreeMap::new();
    for unit in wave {
        if let Some(bad) = deps
            .get(unit)
            .and_then(|needs| needs.iter().find(|n| failed.contains_key(*n)))
        {
            let _f = failed.insert(unit.clone(), format!("dependency `{bad}` failed"));
            let _r = remaining.remove(unit);
            continue;
        }
        if cache_keys {
            let text = texts.get(unit).map_or(&[][..], Vec::as_slice);
            let key = unit_key(ws.root(), tool.version(), unit, text, deps.get(unit))?;
            if is_unit_built(ws.root(), unit, &key)? {
                let _r = remaining.remove(unit);
                continue;
            }
            let _k = keys.insert(unit.clone(), key);
        }
        jobs.push((
            unit.clone(),
            tool.compile_with(ws.root(), ws.options(), unit),
        ));
    }
    Ok((jobs, keys))
}

fn ready_wave(
    remaining: &BTreeSet<String>,
    unit_set: &BTreeSet<String>,
    deps: &BTreeMap<String, BTreeSet<String>>,
) -> Result<Vec<String>, ReceiptError> {
    let wave: Vec<String> = remaining
        .iter()
        .filter(|u| {
            deps.get(*u).is_none_or(|needs| {
                needs
                    .iter()
                    .all(|n| !unit_set.contains(n) || !remaining.contains(n))
            })
        })
        .cloned()
        .collect();
    if wave.is_empty() {
        return Err(ReceiptError::invalid(
            "cycle detected among Rocq dependencies".to_owned(),
        ));
    }
    Ok(wave)
}

fn unit_key(
    root: &Path,
    version: &str,
    unit: &str,
    text: &[u8],
    needs: Option<&BTreeSet<String>>,
) -> Result<String, ReceiptError> {
    let mut buf = format!("{version}\n{unit}\n{}\n", sha256(text));
    if let Some(needs) = needs {
        for n in needs {
            let compiled = sha256_of(&root.join(n).with_extension("vo"))?.unwrap_or_default();
            buf.push_str(&format!("{n} {compiled}\n"));
        }
    }
    Ok(sha256(buf))
}

fn is_unit_built(root: &Path, unit: &str, key: &str) -> Result<bool, ReceiptError> {
    let Some(compiled) = sha256_of(&root.join(unit).with_extension("vo"))? else {
        return Ok(false);
    };
    let held = std::fs::read_to_string(root.join(unit).with_extension("key")).unwrap_or_default();
    Ok(held == format!("{key} {compiled}\n"))
}

fn record_unit_built(root: &Path, unit: &str, key: &str) -> Result<(), ReceiptError> {
    let Some(compiled) = sha256_of(&root.join(unit).with_extension("vo"))? else {
        return Err(ReceiptError::invalid(format!("rocq wrote no {unit}o")));
    };
    let file = root.join(unit).with_extension("key");
    std::fs::write(&file, format!("{key} {compiled}\n")).map_err(|e| ReceiptError::io(&file, &e))
}
