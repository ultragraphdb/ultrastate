// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;
use std::path::{Path, PathBuf};

use crate::PublishReport;

/// What a run of `gen` wrote: the crate's folder or the file, the storage types of `Int` and
/// `Set`, and for a crate what publishing changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenReport {
    path: PathBuf,
    int_type: String,
    set_type: String,
    publish: Option<PublishReport>,
}

impl GenReport {
    pub(crate) fn new(
        path: &Path,
        (int_type, set_type): (String, String),
        publish: Option<PublishReport>,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            int_type,
            set_type,
            publish,
        }
    }

    /// The crate's folder, or the file written.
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

    /// What publishing the crate changed; `None` for a single file.
    #[must_use]
    pub fn publish(&self) -> Option<&PublishReport> {
        self.publish.as_ref()
    }
}

impl fmt::Display for GenReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "wrote {} (Int = {}, Set = {})",
            self.path.display(),
            self.int_type,
            self.set_type
        )?;
        if let Some(publish) = &self.publish {
            write!(f, "\n{publish}")?;
        }
        Ok(())
    }
}
