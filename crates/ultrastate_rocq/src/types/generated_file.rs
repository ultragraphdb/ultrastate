// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

/// A file of the folder `out/`: its path there and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedFile {
    path: PathBuf,
    text: String,
}

impl GeneratedFile {
    pub(crate) fn new(path: &str, text: String) -> Self {
        Self {
            path: PathBuf::from(path),
            text,
        }
    }

    /// The path from the folder `out/`.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}
