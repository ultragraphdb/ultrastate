// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

/// A file of a generated crate: its path from the crate's folder, and its text below the
/// provenance header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedFile {
    path: PathBuf,
    body: String,
}

impl GeneratedFile {
    /// The file at `path` with `body` below its header.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>, body: String) -> Self {
        Self {
            path: path.into(),
            body,
        }
    }

    /// The path from the crate's folder: `Cargo.toml`, `src/lib.rs`, `src/types/node/mod.rs`.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The text below the header.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }
}
