// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use ultrastate_tla::SpecPaths;

use crate::GenError;

/// The keys of the file, each given once.
const KEYS: [&str; 5] = ["edition", "rust-version", "version", "license", "publish"];

/// What the manifest of a crate that inherits nothing states of the crate: the file `crate.toml`
/// beside the specification's `config.path`, one line `<key> = "<text>"` for each of `edition`,
/// `rust-version`, `version` and `license`, and `publish = true` or `publish = false`. Blank lines
/// and lines that start with `#` are skipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrateSettings {
    /// The texts, in the order of [`KEYS`].
    texts: [String; 4],
    publish: bool,
}

impl CrateSettings {
    /// The name of the file.
    pub const FILE: &'static str = "crate.toml";

    /// The file of the specification folder `spec`: beside the nearest `config.path` at or above it.
    ///
    /// # Errors
    /// [`GenError::Usage`] without a `config.path`.
    pub fn file_of(spec: &Path) -> Result<PathBuf, GenError> {
        (spec.ancestors())
            .find(|folder| folder.join(SpecPaths::FILE).is_file())
            .map(|folder| folder.join(Self::FILE))
            .ok_or_else(|| {
                GenError::Usage(format!(
                    "--manifest=standalone reads {} beside {}, and no such file lies at or above {}",
                    Self::FILE,
                    SpecPaths::FILE,
                    spec.display()
                ))
            })
    }

    /// The settings the file `file` holds.
    ///
    /// # Errors
    /// [`GenError::Io`] when it cannot be read, and [`GenError::Usage`] when a line is not
    /// `<key> = <value>`, a key is unknown, given twice or missing, a text holds a quote or a
    /// backslash or is empty, `publish` is no boolean, or the edition is not one that the generator
    /// formats for.
    pub fn read(file: &Path) -> Result<Self, GenError> {
        let refused = |what: String| GenError::Usage(format!("{}: {what}", file.display()));
        let text = std::fs::read_to_string(file).map_err(|error| GenError::io(file, &error))?;
        let mut found: [Option<&str>; 5] = [None; 5];
        let lines = text.lines().map(str::trim);
        for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
            let (key, value) = line
                .split_once('=')
                .map(|(key, value)| (key.trim(), value.trim()))
                .ok_or_else(|| refused(format!("`{line}` is not `<key> = <value>`")))?;
            let slot = (KEYS.iter().zip(&mut found))
                .find_map(|(known, slot)| (*known == key).then_some(slot))
                .ok_or_else(|| refused(format!("`{key}` is none of {}", KEYS.join(", "))))?;
            if slot.replace(value).is_some() {
                return Err(refused(format!("`{key}` is given twice")));
            }
        }
        let value = |key: &str| {
            let at = KEYS.iter().position(|known| *known == key);
            at.and_then(|at| found.get(at).copied().flatten())
                .ok_or_else(|| refused(format!("`{key}` is missing")))
        };
        let quoted = |key: &str| {
            let given = value(key)?;
            (given
                .strip_prefix('"')
                .and_then(|rest| rest.strip_suffix('"')))
            .filter(|inner| !inner.is_empty() && !inner.contains(['"', '\\']))
            .map(str::to_owned)
            .ok_or_else(|| refused(format!("`{key} = {given}`: not a text in quotes")))
        };
        let texts = [
            quoted("edition")?,
            quoted("rust-version")?,
            quoted("version")?,
            quoted("license")?,
        ];
        let [edition, ..] = &texts;
        if !matches!(edition.as_str(), "2021" | "2024") {
            return Err(refused(format!("the edition {edition}, not 2021 or 2024")));
        }
        let publish = match value("publish")? {
            "true" => true,
            "false" => false,
            other => return Err(refused(format!("`publish = {other}`: not true or false"))),
        };
        Ok(Self { texts, publish })
    }

    /// These settings, of a crate that is not published.
    #[must_use]
    pub fn unpublished(self) -> Self {
        Self {
            publish: false,
            ..self
        }
    }

    /// The edition.
    #[must_use]
    pub fn edition(&self) -> &str {
        let [edition, ..] = &self.texts;
        edition
    }

    /// The keys and their values, as lines of a manifest's `[package]`.
    #[must_use]
    pub fn lines(&self) -> String {
        let texts: String = (KEYS.iter().zip(&self.texts))
            .map(|(key, text)| format!("{key} = \"{text}\"\n"))
            .collect();
        format!("{texts}publish = {}\n", self.publish)
    }
}
