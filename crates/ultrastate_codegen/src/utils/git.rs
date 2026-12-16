// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Facts from `git` for the provenance header.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `git` run in `dir` with `args`: its trimmed output, or `unknown` when it fails.
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map_or_else(
            || "unknown".to_owned(),
            |output| String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        )
}

/// The last commit that changed one of `files`, abbreviated to 12 digits, `none` when no commit
/// holds them, `unknown` when `git` fails, marked when one has uncommitted changes; `git` runs
/// in `dir`.
pub(crate) fn last_commit(dir: &Path, files: &[PathBuf]) -> String {
    let paths: Vec<String> = files.iter().map(|p| p.display().to_string()).collect();
    let of_files = |args: &[&str]| {
        let mut all = args.to_vec();
        all.extend(paths.iter().map(String::as_str));
        git(dir, &all)
    };
    let last = of_files(&["log", "-1", "--abbrev=12", "--format=%h", "--"]);
    let last = if last.is_empty() { "none" } else { &last };
    if last == "unknown" || of_files(&["status", "--porcelain", "--"]).is_empty() {
        last.to_owned()
    } else {
        format!("{last}, uncommitted changes")
    }
}
