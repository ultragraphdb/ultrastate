// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod provenance_header;

use std::path::{Path, PathBuf};

use ultrastate_tla::ObligationSettings;

use crate::GenError;
use crate::utils::files::sha256_of_files;
use crate::utils::git::{git, last_commit};
use crate::utils::utc::utc_now;

/// What made a generated file, from what, and when: the header every generated file opens with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    generated: String,
    source: String,
    inputs: String,
    commit: String,
    model: String,
    sizes: Option<String>,
    checked: bool,
    budget: u64,
    command: String,
}

impl Provenance {
    /// The provenance of a file generated now from the module file `source`, read with the
    /// files `inputs` (the model's configuration and every module), under the model constants
    /// `model` (as `N = 3, ...`), by `command`. The source is a path from the root of the
    /// repository that holds `spec_dir`, so the header names no machine. The inputs are named by
    /// content: the SHA-256 of one line `<sha256>  <file name>` for each, in the order of the
    /// names, as `sha256sum` prints them. The commit is the last that changed one of them.
    ///
    /// # Errors
    /// [`GenError::Io`] when one of `inputs` cannot be read.
    pub fn collect(
        spec_dir: &Path,
        source: &Path,
        inputs: &[PathBuf],
        model: &str,
        command: &str,
    ) -> Result<Self, GenError> {
        let top = git(spec_dir, &["rev-parse", "--show-toplevel"]);
        let shown = source.strip_prefix(&top).unwrap_or(source);
        Ok(Self::new(
            &utc_now(),
            &shown.display().to_string(),
            &sha256_of_files(inputs)?,
            model,
            command,
        )
        .with_commit(&last_commit(spec_dir, inputs)))
    }

    /// The provenance with each part given: the time, the source path, the SHA-256 of the
    /// inputs, the model constants and the command; the commit is unknown, the obligations are
    /// not checked, and their budget is the default.
    #[must_use]
    pub fn new(generated: &str, source: &str, inputs: &str, model: &str, command: &str) -> Self {
        Self {
            generated: generated.to_owned(),
            source: source.to_owned(),
            inputs: inputs.to_owned(),
            commit: "unknown".to_owned(),
            model: model.to_owned(),
            sizes: None,
            checked: false,
            budget: ObligationSettings::new().budget(),
            command: command.to_owned(),
        }
    }

    /// This provenance, with `commit` named for information: no check reads it, and a file
    /// whose header differs in it alone is not written again.
    #[must_use]
    pub fn with_commit(self, commit: &str) -> Self {
        Self {
            commit: commit.to_owned(),
            ..self
        }
    }

    /// This provenance, with the obligations checked before the files were written when
    /// `checked`.
    #[must_use]
    pub fn with_obligations(self, checked: bool) -> Self {
        Self { checked, ..self }
    }

    /// This provenance, of a crate printed for the constants `sizes`, if not for the model's.
    #[must_use]
    pub fn with_sizes(self, sizes: Option<&str>) -> Self {
        Self {
            sizes: sizes.map(str::to_owned),
            ..self
        }
    }

    /// This provenance, with the obligations' budget of `budget` evaluations a check.
    #[must_use]
    pub fn with_budget(self, budget: u64) -> Self {
        Self { budget, ..self }
    }
}
