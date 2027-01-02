// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Parallel Rocq dependency compilation and library/spec preparation for `CoreGate`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::build::CoreWorkspace;
use crate::types::core_gate::printed_core::{
    of_message_print_probe, parse_of_message, parse_spec_print, spec_print_probe, PrintedCoreSpec,
};
use crate::types::rocq_gate::{read_deps, Outcome, RocqTool};
use crate::utils::hash::{files_below, posix_relative, sha256, sha256_of};
use crate::{ReceiptError, Runner};

/// Copies `lib_src` into `<build>/lib` and `step_src` into `<build>/step`, compiling both with
/// `.key` caching via `rocq dep`.
pub(crate) fn build_libraries(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    lib_src: &Path,
    step_src: &Path,
    runner: Runner,
) -> Result<(), ReceiptError> {
    let mut sources = Vec::new();
    let mut texts = BTreeMap::new();
    let mut kept = BTreeSet::new();
    for (prefix, dir) in [("lib", lib_src), ("step", step_src)] {
        for path in files_below(dir)? {
            let rel = posix_relative(&path, dir);
            if !rel.ends_with(".v") {
                continue;
            }
            let target = format!("{prefix}/{rel}");
            let bytes = std::fs::read(&path).map_err(|error| ReceiptError::io(&path, &error))?;
            ws.write(&target, &bytes)?;
            let _k = kept.insert(target.clone());
            let _t = texts.insert(target.clone(), bytes);
            sources.push(target);
        }
        sweep_folder(&ws.root().join(prefix), ws.root(), &kept)?;
    }
    sources.sort();
    let failed = compile_dag(ws, tool, &sources, &texts, true, None, runner)?;
    if let Some((unit, why)) = failed.into_iter().next() {
        return Err(ReceiptError::invalid(format!(
            "shared Rocq library `{unit}` failed to compile: {why}"
        )));
    }
    Ok(())
}

/// Copies `Spec.v`, compiles it, and prints its declarations (plus `of_message` for cluster specs).
pub(crate) fn compile_and_print_spec(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    spec_path: &Path,
    instance: &str,
    runner: Runner,
) -> Result<PrintedCoreSpec, ReceiptError> {
    let spec_bytes =
        std::fs::read(spec_path).map_err(|error| ReceiptError::io(spec_path, &error))?;
    let spec_rel = ws.rel_file("Spec.v");
    ws.write(&spec_rel, &spec_bytes)?;
    let _spec_out = run_single_rocq(ws, tool, &spec_rel, runner, "Proof.Spec")?;

    let print_rel = ws.rel_probe("print_spec");
    ws.write(&print_rel, spec_print_probe(instance).as_bytes())?;
    let out = run_single_rocq(ws, tool, &print_rel, runner, "print_spec")?;
    let mut spec = parse_spec_print(&out).map_err(ReceiptError::invalid)?;

    if spec.is_cluster() {
        let msg_rel = ws.rel_probe("print_of_message");
        ws.write(&msg_rel, of_message_print_probe().as_bytes())?;
        let msg_out = run_single_rocq(ws, tool, &msg_rel, runner, "print_of_message")?;
        let map = parse_of_message(&msg_out).map_err(ReceiptError::invalid)?;
        spec.set_arrival_message(map);
    }
    Ok(spec)
}

/// Compiles `units` in topological waves using `rocq dep` and optional `.key` caching.
pub(super) fn compile_dag(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    units: &[String],
    texts: &BTreeMap<String, Vec<u8>>,
    cache_keys: bool,
    only_roots: Option<&BTreeSet<String>>,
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
    let mut remaining = match only_roots {
        Some(roots) => transitive_closure(roots, &unit_set, &deps),
        None => unit_set.clone(),
    };
    let mut failed: BTreeMap<String, String> = BTreeMap::new();
    while !remaining.is_empty() {
        let wave = ready_wave(&remaining, &unit_set, &deps)?;
        let mut jobs = Vec::new();
        let mut keys = BTreeMap::new();
        for unit in &wave {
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

fn transitive_closure(
    roots: &BTreeSet<String>,
    unit_set: &BTreeSet<String>,
    deps: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeSet<String> {
    let mut visited = BTreeSet::new();
    let mut stack: Vec<String> = roots
        .iter()
        .filter(|u| unit_set.contains(*u))
        .cloned()
        .collect();
    while let Some(unit) = stack.pop() {
        if !visited.insert(unit.clone()) {
            continue;
        }
        if let Some(needs) = deps.get(&unit) {
            for dep in needs {
                if unit_set.contains(dep) && !visited.contains(dep) {
                    stack.push(dep.clone());
                }
            }
        }
    }
    visited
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

fn run_single_rocq(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    rel_file: &str,
    runner: Runner,
    label: &str,
) -> Result<String, ReceiptError> {
    let job = tool.compile_with(ws.root(), ws.options(), rel_file);
    let mut output = String::new();
    let mut err: Option<ReceiptError> = None;
    runner.run(vec![((), job)], |(), report| {
        let text = String::from_utf8_lossy(report.output()).into_owned();
        if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output(label, report.output())?;
            err = Some(ReceiptError::invalid(format!("{label} failed: {fail}")));
        } else {
            output = text;
        }
        Ok(Vec::new())
    })?;
    match err {
        Some(error) => Err(error),
        None => Ok(output),
    }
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
    std::fs::write(&file, format!("{key} {compiled}\n"))
        .map_err(|error| ReceiptError::io(&file, &error))
}

fn sweep_folder(folder: &Path, root: &Path, kept: &BTreeSet<String>) -> Result<(), ReceiptError> {
    for file in files_below(folder)? {
        let rel = posix_relative(&file, root);
        let (parent, name) = rel.rsplit_once('/').unwrap_or(("", &rel));
        let stem = name.trim_start_matches('.').split('.').next();
        let source = format!("{parent}/{}.v", stem.unwrap_or_default());
        if !kept.contains(&source) {
            std::fs::remove_file(&file).map_err(|error| ReceiptError::io(&file, &error))?;
        }
    }
    Ok(())
}
