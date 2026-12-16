// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod gen_report_display;

use std::path::{Path, PathBuf};

use crate::PublishReport;

/// What a run of `gen` wrote: the crate's folder, the storage types of `Int` and `Set`, what
/// publishing changed, if the run wrote a check crate, what publishing it changed, and the file
/// `config.path`, if the run wrote one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenReport {
    path: PathBuf,
    int_type: String,
    set_type: String,
    publish: PublishReport,
    check: Option<PublishReport>,
    paths: Option<PathBuf>,
}

impl GenReport {
    pub(crate) fn new(
        path: &Path,
        (int_type, set_type): (String, String),
        publish: PublishReport,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            int_type,
            set_type,
            publish,
            check: None,
            paths: None,
        }
    }

    /// This report, with `check`, what publishing the check crate changed.
    #[must_use]
    pub(crate) fn with_check(self, check: PublishReport) -> Self {
        Self {
            check: Some(check),
            ..self
        }
    }

    /// This report, with `paths`, the file `config.path` the run wrote, if it wrote one.
    #[must_use]
    pub(crate) fn with_paths(self, paths: Option<PathBuf>) -> Self {
        Self { paths, ..self }
    }

    /// The crate's folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The storage type of `Int`.
    #[must_use]
    pub fn int_type(&self) -> &str {
        &self.int_type
    }

    /// The storage type of `Set`.
    #[must_use]
    pub fn set_type(&self) -> &str {
        &self.set_type
    }

    /// What publishing the crate changed.
    #[must_use]
    pub fn publish(&self) -> &PublishReport {
        &self.publish
    }

    /// What publishing the check crate changed, if the run wrote one.
    #[must_use]
    pub fn check(&self) -> Option<&PublishReport> {
        self.check.as_ref()
    }

    /// The file `config.path` the run wrote, if it wrote one.
    #[must_use]
    pub fn paths(&self) -> Option<&Path> {
        self.paths.as_deref()
    }
}
