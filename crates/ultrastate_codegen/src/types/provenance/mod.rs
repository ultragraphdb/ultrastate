// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod provenance_header;

use std::path::{Path, PathBuf};

use ultrastate_tla::ObligationSettings;

use crate::utils::git::git;
use crate::utils::utc::utc_now;

/// What made a generated file, from what, and when: the header every generated file opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    generated: String,
    source: String,
    commit: String,
    committed: bool,
    model: String,
    checked: bool,
    budget: u64,
    command: String,
}

impl Provenance {
    /// The provenance of a file generated now from the module file `source`, read with the
    /// files `inputs` (the model's configuration and every module), under the model constants
    /// `model` (as `N = 3, ...`), by `command`. `git` runs in `spec_dir`. The source is a path
    /// from the repository's root, so the header names no machine. Its commit is the last that
    /// changed one of `inputs`, so a commit that changes none of them changes no header, and
    /// `none` when none did; it is marked uncommitted when any of `inputs` has uncommitted
    /// changes.
    #[must_use]
    pub fn collect(
        spec_dir: &Path,
        source: &Path,
        inputs: &[PathBuf],
        model: &str,
        command: &str,
    ) -> Self {
        let top = git(spec_dir, &["rev-parse", "--show-toplevel"]);
        let shown = source.strip_prefix(&top).map_or_else(
            |_| source.display().to_string(),
            |p| p.display().to_string(),
        );
        let paths: Vec<String> = inputs.iter().map(|p| p.display().to_string()).collect();
        let mut args = vec!["status", "--porcelain", "--"];
        args.extend(paths.iter().map(String::as_str));
        let dirty = git(spec_dir, &args);
        let mut log = vec!["log", "-1", "--format=%H", "--"];
        log.extend(paths.iter().map(String::as_str));
        let last = git(spec_dir, &log);
        let commit = match last.get(..12) {
            Some(short) if last != "unknown" => short.to_owned(),
            Some(_) | None if last.is_empty() => "none".to_owned(),
            Some(_) | None => last,
        };
        Self::new(
            &utc_now(),
            &shown,
            &commit,
            dirty.is_empty(),
            model,
            command,
        )
    }

    /// The provenance with each part given: the time, the source path and its commit, whether
    /// the source is committed, the model constants and the command; the obligations are not
    /// checked, and their budget is the default.
    #[must_use]
    pub fn new(
        generated: &str,
        source: &str,
        commit: &str,
        committed: bool,
        model: &str,
        command: &str,
    ) -> Self {
        Self {
            generated: generated.to_owned(),
            source: source.to_owned(),
            commit: commit.to_owned(),
            committed,
            model: model.to_owned(),
            checked: false,
            budget: ObligationSettings::new().budget(),
            command: command.to_owned(),
        }
    }

    /// This provenance, with the obligations checked before the files were written when
    /// `checked`.
    #[must_use]
    pub fn with_obligations(self, checked: bool) -> Self {
        Self { checked, ..self }
    }

    /// This provenance, with the obligations' budget of `budget` evaluations a check.
    #[must_use]
    pub fn with_budget(self, budget: u64) -> Self {
        Self { budget, ..self }
    }
}
