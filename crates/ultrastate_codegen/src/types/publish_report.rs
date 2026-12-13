// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;
use std::path::{Path, PathBuf};

/// What publishing a crate changed: the files written, kept unchanged, and removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishReport {
    dir: PathBuf,
    written: Vec<PathBuf>,
    kept: Vec<PathBuf>,
    removed: Vec<PathBuf>,
}

impl PublishReport {
    pub(crate) fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
            written: Vec::new(),
            kept: Vec::new(),
            removed: Vec::new(),
        }
    }

    /// The files written: new, changed, or edited by hand.
    #[must_use]
    pub fn written(&self) -> &[PathBuf] {
        &self.written
    }

    /// The files whose code was unchanged, left as they were, header included.
    #[must_use]
    pub fn kept(&self) -> &[PathBuf] {
        &self.kept
    }

    /// The generated files the run no longer produces, removed.
    #[must_use]
    pub fn removed(&self) -> &[PathBuf] {
        &self.removed
    }

    pub(crate) fn write(&mut self, path: PathBuf) {
        self.written.push(path);
    }

    pub(crate) fn keep(&mut self, path: PathBuf) {
        self.kept.push(path);
    }

    pub(crate) fn remove(&mut self, path: PathBuf) {
        self.removed.push(path);
    }
}

impl fmt::Display for PublishReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "published {}: {} written, {} unchanged, {} removed",
            self.dir.display(),
            self.written.len(),
            self.kept.len(),
            self.removed.len()
        )
    }
}
