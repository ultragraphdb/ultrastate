// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The comparison of the translation with `tla-rs`: cases, written as Rocq files, that state that
//! the executable form in `Exec.v` computes at each configuration what `tla-rs` computes from the
//! TLA+ specification.

mod case_counts;
mod case_error;
mod case_limits;
mod changed;
mod chosen;
mod compared;
mod coverage;
mod draw;
mod pairs;
mod reachable;
mod shown;
mod steps;
mod subject;
mod table;
mod text;
mod trial;
mod types_of;
mod written;

pub use case_counts::CaseCounts;
pub use case_limits::CaseLimits;

use std::path::{Path, PathBuf};

use ultrastate_tla::TlaModel;

use crate::RocqError;
use crate::types::ir::UnionTy;
use crate::types::translation::{Translation, module_paths};
use compared::compared;
use coverage::Coverage;

/// The file in the folder of the cases that names the files written there.
const INDEX: &str = "cases.txt";

/// The case files of a translation at the configurations its `proof.txt` names.
#[derive(Clone, Debug)]
pub struct Cases {
    files: Vec<(String, String)>,
    counts: Vec<CaseCounts>,
    notes: Vec<String>,
}

impl Cases {
    /// The cases of `translation`, read from the folder `rocq`, at each of its configurations.
    ///
    /// # Errors
    /// - an error of loading a configuration or of evaluating the specification;
    /// - a value the translation has no name for;
    /// - when the cases leave out what they must show: an arm of `Step` or an action of `Next`
    ///   never taken, or never left untaken; a property never false, or never true; a constant
    ///   with one value at all configurations; assumptions that hold at no configuration.
    pub fn compute(
        rocq: &Path,
        translation: &Translation,
        limits: &CaseLimits,
    ) -> Result<Self, RocqError> {
        let (root, library) = module_paths(rocq, translation.proof())?;
        let names = translation.proof().configurations();
        let configs: Vec<PathBuf> = names.iter().map(|name| rocq.join(name)).collect();
        let models = TlaModel::load_configurations(&root, &library, &configs)?;
        let schema = &translation.schema;
        let tags: Vec<String> = schema
            .of(UnionTy::Event)
            .map(|item| item.tag.clone())
            .collect();
        let mut coverage = Coverage::new(&tags);
        let mut cases = Self {
            files: Vec::new(),
            counts: Vec::new(),
            notes: Vec::new(),
        };
        for (name, model) in names.iter().zip(&models) {
            let one = compared(
                translation,
                model,
                (name, &stem(name)),
                limits,
                &mut coverage,
            )?;
            cases.files.extend(one.files);
            cases.counts.push(one.counts);
        }
        let missing = coverage.missing();
        if !missing.is_empty() {
            let what = format!(
                "cases that leave out what they must show:\n- {}",
                missing.join("\n- ")
            );
            return Err(RocqError::new(&what, None));
        }
        cases.notes = coverage.notes();
        Ok(cases)
    }

    /// The name and the text of each file.
    pub fn files(&self) -> impl Iterator<Item = (&str, &str)> {
        self.files
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str()))
    }

    /// The numbers of cases at each configuration.
    #[must_use]
    pub fn counts(&self) -> &[CaseCounts] {
        &self.counts
    }

    /// What the cases do not show, without being refused: each conjunct of a property that no
    /// case shows false while the others hold.
    #[must_use]
    pub fn notes(&self) -> &[String] {
        &self.notes
    }

    /// Writes the files into the folder `dir`, which it creates if missing, with the index
    /// `cases.txt` of their names; removes the files that the index there named before.
    ///
    /// # Errors
    /// An error of the file system.
    pub fn write(&self, dir: &Path) -> Result<(), RocqError> {
        let refuse =
            |error: std::io::Error| RocqError::new(&format!("{}: {error}", dir.display()), None);
        std::fs::create_dir_all(dir).map_err(refuse)?;
        if let Ok(index) = std::fs::read_to_string(dir.join(INDEX)) {
            for name in index.lines().filter(|name| is_case_file(name)) {
                let old = dir.join(name);
                if old.exists() {
                    std::fs::remove_file(old).map_err(refuse)?;
                }
            }
        }
        let mut index = String::new();
        for (name, text) in &self.files {
            std::fs::write(dir.join(name), text).map_err(refuse)?;
            index.push_str(name);
            index.push('\n');
        }
        std::fs::write(dir.join(INDEX), index).map_err(refuse)
    }
}

/// The beginning of the names of a configuration's files: the stem of its path, each character
/// that Rocq does not allow in a name replaced by `_`.
fn stem(configuration: &str) -> String {
    let path = Path::new(configuration);
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy())
        .unwrap_or_default();
    let stem: String = stem
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if stem.starts_with(|c: char| c.is_ascii_alphabetic()) {
        stem
    } else {
        format!("C{stem}")
    }
}

/// Whether `name` is the name of a file that [`Cases::write`] writes: no folder, ending in `.v`.
fn is_case_file(name: &str) -> bool {
    name.ends_with(".v") && !name.contains(['/', '\\']) && !name.starts_with('.')
}
