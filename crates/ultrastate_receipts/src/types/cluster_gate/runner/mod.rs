// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Workspace management, shared library compilation, and probe execution for `ClusterGate`.

mod dag;
mod explorer;

pub(super) use dag::compile_dag;
pub(super) use explorer::{rewrite_staged_manifest, stage_and_run_explorer};

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::types::rocq_gate::{listed_axioms, Outcome, RocqTool, Verdict};
use crate::utils::hash::{files_below, posix_relative};
use crate::{ReceiptError, Runner};

/// Workspace layout inside `--build` for verifying one cluster.
pub(super) struct ClusterWorkspace {
    root: PathBuf,
    rel: String,
    options: Vec<String>,
}

impl ClusterWorkspace {
    pub(super) fn new(build_root: &Path, rel: &str) -> Self {
        let rel = if rel.is_empty() {
            "root".to_owned()
        } else {
            rel.trim_start_matches('/').to_owned()
        };
        let options = vec![
            "-Q".to_owned(),
            "lib".to_owned(),
            "UltraState".to_owned(),
            "-Q".to_owned(),
            "step".to_owned(),
            "UltraStep".to_owned(),
            "-Q".to_owned(),
            "cluster".to_owned(),
            "UltraCluster".to_owned(),
            "-Q".to_owned(),
            format!("{rel}/files"),
            "Proof".to_owned(),
        ];
        Self {
            root: build_root.to_path_buf(),
            rel,
            options,
        }
    }

    pub(super) fn root(&self) -> &Path {
        &self.root
    }

    pub(super) fn options(&self) -> &[String] {
        &self.options
    }

    pub(super) fn states_work_dir(&self) -> PathBuf {
        self.root.join(&self.rel).join("states_work")
    }

    pub(super) fn rel_file(&self, name: &str) -> String {
        format!("{}/files/{name}", self.rel)
    }

    pub(super) fn rel_probe(&self, name: &str) -> String {
        format!("{}/probes/{name}.v", self.rel)
    }

    pub(super) fn clear_sub(&self, sub: &str) -> Result<(), ReceiptError> {
        let dir = self.root.join(&self.rel).join(sub);
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(|e| ReceiptError::io(&dir, &e))?;
        }
        create_dir(&dir)
    }

    pub(super) fn clear_all(&self) -> Result<(), ReceiptError> {
        let base = self.root.join(&self.rel);
        if base.exists() {
            std::fs::remove_dir_all(&base).map_err(|e| ReceiptError::io(&base, &e))?;
        }
        for sub in ["files", "probes", "outputs", "states_work"] {
            create_dir(&base.join(sub))?;
        }
        Ok(())
    }

    pub(super) fn write(&self, rel: &str, bytes: &[u8]) -> Result<(), ReceiptError> {
        let path = self.root.join(rel);
        create_dir(path.parent().unwrap_or(&self.root))?;
        std::fs::write(&path, bytes).map_err(|e| ReceiptError::io(&path, &e))
    }

    pub(super) fn keep_output(&self, name: &str, output: &[u8]) -> Result<(), ReceiptError> {
        self.write(&format!("{}/outputs/{name}.txt", self.rel), output)
    }
}

/// Copies and compiles `lib/`, `step/`, and `cluster/` libraries with `.key` caching.
pub(super) fn build_cluster_libraries(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    lib_src: &Path,
    step_src: &Path,
    cluster_src: &Path,
    runner: Runner,
) -> Result<(), ReceiptError> {
    let mut sources = Vec::new();
    let mut texts = BTreeMap::new();
    for (prefix, dir) in [
        ("lib", lib_src),
        ("step", step_src),
        ("cluster", cluster_src),
    ] {
        if !dir.is_dir() {
            return Err(ReceiptError::invalid(format!(
                "missing shared Rocq `{prefix}` library: `{}` is no folder",
                dir.display()
            )));
        }
        let mut kept = BTreeSet::new();
        for path in files_below(dir)? {
            let rel = posix_relative(&path, dir);
            if !rel.ends_with(".v") {
                continue;
            }
            let target = format!("{prefix}/{rel}");
            let bytes = std::fs::read(&path).map_err(|e| ReceiptError::io(&path, &e))?;
            ws.write(&target, &bytes)?;
            let _k = kept.insert(target.clone());
            let _t = texts.insert(target.clone(), bytes);
            sources.push(target);
        }
        sweep_folder(&ws.root().join(prefix), ws.root(), &kept)?;
    }
    sources.sort();
    let failed = compile_dag(ws, tool, &sources, &texts, true, runner)?;
    if let Some((unit, why)) = failed.into_iter().next() {
        return Err(ReceiptError::invalid(format!(
            "shared Rocq library `{unit}` failed to compile: {why}"
        )));
    }
    Ok(())
}

/// Runs a single Rocq file and returns its stdout (or `Err` if compilation fails).
pub(super) fn run_single_rocq(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    rel_file: &str,
    label: &str,
    runner: Runner,
) -> Result<String, ReceiptError> {
    let job = tool.compile_with(ws.root(), ws.options(), rel_file);
    let mut output = String::new();
    let mut err = None;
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

/// Runs a single probe file and evaluates `Print Assumptions proved.` against `axioms_text`.
pub(super) fn run_probe(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    claim: &str,
    probe_text: &str,
    axioms_text: &str,
    runner: Runner,
) -> Result<Outcome, ReceiptError> {
    let mut outcomes = run_probe_batch(
        ws,
        tool,
        &[(claim.to_owned(), probe_text.to_owned())],
        axioms_text,
        runner,
    )?;
    Ok(outcomes
        .remove(claim)
        .unwrap_or_else(|| Outcome::NotTried(format!("{claim} did not finish"))))
}

/// Runs multiple probe files in parallel and evaluates each against `axioms_text`.
pub(super) fn run_probe_batch(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    probes: &[(String, String)],
    axioms_text: &str,
    runner: Runner,
) -> Result<BTreeMap<String, Outcome>, ReceiptError> {
    let listed = listed_axioms(axioms_text);
    let mut jobs = Vec::with_capacity(probes.len());
    for (claim, text) in probes {
        let rel = ws.rel_probe(claim);
        ws.write(&rel, text.as_bytes())?;
        jobs.push((
            claim.clone(),
            tool.compile_with(ws.root(), ws.options(), &rel),
        ));
    }
    let mut outcomes = BTreeMap::new();
    runner.run(jobs, |claim, report| {
        let text = String::from_utf8_lossy(report.output());
        let outcome = if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output(&claim, report.output())?;
            fail
        } else {
            match Verdict::read(&text, &listed) {
                Verdict::Closed(_) => Outcome::Proved,
                Verdict::Open(axioms) => Outcome::Open(axioms),
                Verdict::Unreadable => {
                    ws.keep_output(&claim, report.output())?;
                    Outcome::Refused("probe output could not be read".to_owned())
                }
            }
        };
        let _o = outcomes.insert(claim, outcome);
        Ok(Vec::new())
    })?;
    Ok(outcomes)
}

fn sweep_folder(folder: &Path, root: &Path, kept: &BTreeSet<String>) -> Result<(), ReceiptError> {
    for file in files_below(folder)? {
        let rel = posix_relative(&file, root);
        let (parent, name) = rel.rsplit_once('/').unwrap_or(("", &rel));
        let stem = name.trim_start_matches('.').split('.').next();
        let source = format!("{parent}/{}.v", stem.unwrap_or_default());
        if !kept.contains(&source) {
            std::fs::remove_file(&file).map_err(|e| ReceiptError::io(&file, &e))?;
        }
    }
    Ok(())
}

pub(super) fn create_dir(dir: &Path) -> Result<(), ReceiptError> {
    std::fs::create_dir_all(dir).map_err(|e| ReceiptError::io(dir, &e))
}
