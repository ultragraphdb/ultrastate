// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The folders of a specification, from the one file `config.path` that names them.

use std::path::{Path, PathBuf};

use crate::utils::paths::join;
use crate::utils::text_files::read_text;
use crate::ReceiptError;

/// The folders `config.path` names, each from the file's own folder. The file holds one line
/// `<name> = <path>` for each of `spec`, `config`, `lib`, `paper` and `out`; blank lines and
/// lines that start with `#` are skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecPaths {
    spec: PathBuf,
    config: PathBuf,
    lib: PathBuf,
    paper: PathBuf,
    out: PathBuf,
}

impl SpecPaths {
    /// The name of the file.
    pub const FILE: &'static str = "config.path";
    /// The names the file gives a folder.
    const NAMES: [&'static str; 5] = ["spec", "config", "lib", "paper", "out"];

    /// The folders the file in `folder` names; an error when a line is not `<name> = <path>`, or
    /// a name is unknown, given twice or missing.
    pub fn read(folder: &Path) -> Result<Self, ReceiptError> {
        let file = join(folder, Self::FILE);
        let shown = file.display();
        let mut found: [Option<PathBuf>; 5] = Default::default();
        for line in read_text(&file)?.split('\n').map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (name, path) = line.split_once('=').unwrap_or((line, ""));
            let (name, path) = (name.trim(), path.trim());
            if path.is_empty() {
                let why = format!("{shown}: `{line}` is not `<name> = <path>`");
                return Err(ReceiptError::invalid(why));
            }
            let Some(at) = Self::NAMES.iter().position(|known| *known == name) else {
                let names = Self::NAMES.join(", ");
                let why = format!("{shown}: `{name}` is none of {names}");
                return Err(ReceiptError::invalid(why));
            };
            if found[at].is_some() {
                let why = format!("{shown}: `{name}` is given twice");
                return Err(ReceiptError::invalid(why));
            }
            found[at] = Some(join(folder, path));
        }
        let [spec, config, lib, paper, out] = found;
        let missing = |at: usize| {
            let why = format!("{shown}: `{}` is missing", Self::NAMES[at]);
            ReceiptError::invalid(why)
        };
        Ok(Self {
            spec: spec.ok_or_else(|| missing(0))?,
            config: config.ok_or_else(|| missing(1))?,
            lib: lib.ok_or_else(|| missing(2))?,
            paper: paper.ok_or_else(|| missing(3))?,
            out: out.ok_or_else(|| missing(4))?,
        })
    }

    /// The folders the nearest file at or above `path` names; `None` without such a file.
    pub fn find(path: &Path) -> Result<Option<Self>, ReceiptError> {
        for folder in path.ancestors() {
            if folder.join(Self::FILE).is_file() {
                return Self::read(folder).map(Some);
            }
        }
        Ok(None)
    }

    /// The folder of the specification's modules.
    #[must_use]
    pub fn spec(&self) -> &Path {
        &self.spec
    }

    /// The folder of the models' configurations.
    #[must_use]
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The folder of the shared modules.
    #[must_use]
    pub fn lib(&self) -> &Path {
        &self.lib
    }

    /// The folder of the paper the specification follows.
    #[must_use]
    pub fn paper(&self) -> &Path {
        &self.paper
    }

    /// The folder of the generated crates and their receipts.
    #[must_use]
    pub fn out(&self) -> &Path {
        &self.out
    }

    /// The folders in which tla-rs finds the modules of a model, in order.
    #[must_use]
    pub fn library(&self) -> Vec<PathBuf> {
        let lib = join(&self.config, "lib");
        vec![
            self.config.clone(),
            lib,
            self.spec.clone(),
            self.lib.clone(),
        ]
    }
}
