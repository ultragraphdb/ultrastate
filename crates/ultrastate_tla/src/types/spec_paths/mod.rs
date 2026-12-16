// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use crate::LoadError;

/// The folders of a specification, as its file [`SpecPaths::FILE`] names them: one line
/// `<name> = <path>` for each of `spec`, `config`, `lib`, `paper` and `out`, each path from the
/// file's own folder. Blank lines and lines that start with `#` are skipped.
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

    /// The folders the file in `folder` names.
    ///
    /// # Errors
    /// [`LoadError::Paths`] when the file cannot be read, a line is not `<name> = <path>`, or a
    /// name is unknown, given twice or missing.
    pub fn read(folder: &Path) -> Result<Self, LoadError> {
        let file = folder.join(Self::FILE);
        let refused = |what: &str| LoadError::Paths(format!("{}: {what}", file.display()));
        let text = std::fs::read_to_string(&file).map_err(|error| refused(&error.to_string()))?;
        let names = ["spec", "config", "lib", "paper", "out"];
        let mut found: [Option<PathBuf>; 5] = Default::default();
        let lines = text.lines().map(str::trim);
        for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let (name, path) = line
                .split_once('=')
                .map(|(name, path)| (name.trim(), path.trim()))
                .filter(|(_, path)| !path.is_empty())
                .ok_or_else(|| refused(&format!("`{line}` is not `<name> = <path>`")))?;
            let slot = (names.iter().zip(&mut found))
                .find_map(|(known, slot)| (*known == name).then_some(slot))
                .ok_or_else(|| refused(&format!("`{name}` is none of {}", names.join(", "))))?;
            if slot.replace(folder.join(path)).is_some() {
                return Err(refused(&format!("`{name}` is given twice")));
            }
        }
        if let Some((name, _)) = names.iter().zip(&found).find(|(_, slot)| slot.is_none()) {
            return Err(refused(&format!("`{name}` is missing")));
        }
        let [spec, config, lib, paper, out] = found.map(Option::unwrap_or_default);
        Ok(Self {
            spec,
            config,
            lib,
            paper,
            out,
        })
    }

    /// The folders the nearest file at or above `from` names; `None` without such a file.
    ///
    /// # Errors
    /// The errors of [`SpecPaths::read`] on that file.
    pub fn find(from: &Path) -> Result<Option<Self>, LoadError> {
        let from = std::fs::canonicalize(from)
            .or_else(|_| std::path::absolute(from))
            .unwrap_or_else(|_| from.to_path_buf());
        from.ancestors()
            .find(|folder| folder.join(Self::FILE).is_file())
            .map(Self::read)
            .transpose()
    }

    /// The folder of the specification's modules.
    #[must_use]
    pub fn spec(&self) -> &Path {
        &self.spec
    }

    /// The folder of the models: each configuration with its root module.
    #[must_use]
    pub fn config(&self) -> &Path {
        &self.config
    }

    /// The folder of the modules the specification uses.
    #[must_use]
    pub fn lib(&self) -> &Path {
        &self.lib
    }

    /// The folder of the reference files.
    #[must_use]
    pub fn paper(&self) -> &Path {
        &self.paper
    }

    /// The folder of the generated crates and their receipts.
    #[must_use]
    pub fn out(&self) -> &Path {
        &self.out
    }
}
