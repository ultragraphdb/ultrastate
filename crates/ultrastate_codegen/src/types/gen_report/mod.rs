// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod gen_report_display;

use std::path::{Path, PathBuf};

use crate::PublishReport;

/// What a run of `gen` wrote: the crate's folder, the storage types of `Int` and `Set`, what
/// publishing changed, and, if the run wrote a check crate, what publishing it changed and the
/// model configuration its oracle loads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenReport {
    path: PathBuf,
    int_type: String,
    set_type: String,
    publish: PublishReport,
    check: Option<PublishReport>,
    check_config: Option<PathBuf>,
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
            check_config: None,
        }
    }

    /// This report, with `check`, what publishing the check crate changed, and `config`, the
    /// model configuration its oracle loads, as a path from the check crate's folder.
    #[must_use]
    pub(crate) fn with_check(self, check: PublishReport, config: &Path) -> Self {
        Self {
            check: Some(check),
            check_config: Some(config.to_path_buf()),
            ..self
        }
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

    /// The model configuration the check crate's oracle loads, as a path from the check crate's
    /// folder, if the run wrote a check crate.
    #[must_use]
    pub fn check_config(&self) -> Option<&Path> {
        self.check_config.as_deref()
    }
}
