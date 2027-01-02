// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Build-folder layout and two-step `rustc` build / `check` execution for `CoreGate`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::types::core_gate::printed_core::PrintedCoreSpec;
use crate::types::rocq_gate::Outcome;
use crate::{Job, ReceiptError, Runner};

/// Workspace layout inside `--build` for verifying one core.
pub(crate) struct CoreWorkspace {
    root: PathBuf,
    core_rel: String,
    options: Vec<String>,
}

impl CoreWorkspace {
    pub(crate) fn new(build_root: &Path, core_rel: &str) -> Self {
        let rel = if core_rel.is_empty() {
            "root".to_owned()
        } else {
            core_rel.trim_start_matches('/').to_owned()
        };
        let options = vec![
            "-Q".to_owned(),
            "lib".to_owned(),
            "UltraState".to_owned(),
            "-Q".to_owned(),
            "step".to_owned(),
            "UltraStep".to_owned(),
            "-Q".to_owned(),
            format!("{rel}/files"),
            "Proof".to_owned(),
        ];
        Self {
            root: build_root.to_path_buf(),
            core_rel: rel,
            options,
        }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn options(&self) -> &[String] {
        &self.options
    }

    pub(crate) fn files_dir(&self) -> PathBuf {
        self.root.join(&self.core_rel).join("files")
    }

    pub(crate) fn bin_dir(&self) -> PathBuf {
        self.root.join(&self.core_rel).join("bin")
    }

    pub(crate) fn rel_file(&self, name: &str) -> String {
        format!("{}/files/{name}", self.core_rel)
    }

    pub(crate) fn rel_probe(&self, name: &str) -> String {
        format!("{}/probes/{name}.v", self.core_rel)
    }

    pub(crate) fn clear_core(&self) -> Result<(), ReceiptError> {
        let core_dir = self.root.join(&self.core_rel);
        if core_dir.exists() {
            std::fs::remove_dir_all(&core_dir)
                .map_err(|error| ReceiptError::io(&core_dir, &error))?;
        }
        for sub in ["files", "probes", "bin", "outputs"] {
            create_dir(&core_dir.join(sub))?;
        }
        Ok(())
    }

    pub(crate) fn write(&self, rel: &str, bytes: &[u8]) -> Result<(), ReceiptError> {
        let path = self.root.join(rel);
        create_dir(path.parent().unwrap_or(&self.root))?;
        std::fs::write(&path, bytes).map_err(|error| ReceiptError::io(&path, &error))
    }

    pub(crate) fn keep_output(&self, name: &str, output: &[u8]) -> Result<(), ReceiptError> {
        self.write(&format!("{}/outputs/{name}.txt", self.core_rel), output)
    }
}

/// Compiles `crate_folder` in two `rustc` steps (`-O -C overflow-checks=on`) into `ws.bin_dir()`
/// and runs `<bin>/check <files_dir>` under `runner`.
///
/// Build/check failures and resource caps return `Ok(Err(outcome))` so the gate reports exit 1
/// on claim `"check"`; IO/runner errors return `Err(ReceiptError)`.
pub(crate) fn build_and_run_check(
    ws: &CoreWorkspace,
    rustc: &OsString,
    edition: &str,
    crate_folder: &Path,
    crate_name: &str,
    spec: &PrintedCoreSpec,
    runner: Runner,
) -> Result<Result<Vec<String>, Outcome>, ReceiptError> {
    let bin_dir = abs_path(&ws.bin_dir());
    let rlib = bin_dir.join(format!("lib{crate_name}.rlib"));
    let check_bin = bin_dir.join("check");
    let lib_rs = abs_path(&crate_folder.join("src/lib.rs"));
    let check_rs = abs_path(&crate_folder.join("src/bin/check.rs"));
    let files_dir = abs_path(&ws.files_dir());
    let extern_arg = format!("{crate_name}={}", rlib.display());

    let lib_job = Job::new(rustc.clone(), ws.root()).args([
        "--edition",
        edition,
        "--crate-type",
        "lib",
        "--crate-name",
        crate_name,
        "-O",
        "-C",
        "overflow-checks=on",
        &lib_rs.to_string_lossy(),
        "-o",
        &rlib.to_string_lossy(),
    ]);
    if let Some(outcome) = run_one_job(runner, lib_job, ws, "rustc_lib")? {
        return Ok(Err(outcome));
    }

    let bin_job = Job::new(rustc.clone(), ws.root()).args([
        "--edition",
        edition,
        "--crate-type",
        "bin",
        "--extern",
        &extern_arg,
        "-O",
        "-C",
        "overflow-checks=on",
        &check_rs.to_string_lossy(),
        "-o",
        &check_bin.to_string_lossy(),
    ]);
    if let Some(outcome) = run_one_job(runner, bin_job, ws, "rustc_bin")? {
        return Ok(Err(outcome));
    }

    let check_job = Job::new(&check_bin, ws.root()).arg(&files_dir);
    if let Some(outcome) = run_one_job(runner, check_job, ws, "check_bin")? {
        return Ok(Err(outcome));
    }

    let mut emitted = vec!["Lib.v".to_owned(), "Init.v".to_owned()];
    for variant in spec.event_variants() {
        emitted.push(format!("Cases_{}.v", variant.name()));
    }
    for name in &emitted {
        if !ws.files_dir().join(name).is_file() {
            return Ok(Err(Outcome::Refused(format!(
                "check binary did not emit `{name}`"
            ))));
        }
    }
    Ok(Ok(emitted))
}

fn run_one_job(
    runner: Runner,
    job: Job,
    ws: &CoreWorkspace,
    label: &str,
) -> Result<Option<Outcome>, ReceiptError> {
    let mut outcome = None;
    runner.run(vec![((), job)], |(), report| {
        let text = String::from_utf8_lossy(report.output());
        if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output(label, report.output())?;
            outcome = Some(fail);
        }
        Ok(Vec::new())
    })?;
    Ok(outcome)
}

fn create_dir(dir: &Path) -> Result<(), ReceiptError> {
    std::fs::create_dir_all(dir).map_err(|error| ReceiptError::io(dir, &error))
}

fn abs_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    path.canonicalize()
        .or_else(|_| std::env::current_dir().map(|cwd| cwd.join(path)))
        .unwrap_or_else(|_| path.to_path_buf())
}
