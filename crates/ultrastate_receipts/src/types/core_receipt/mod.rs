// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A Rocq core receipt (`rocq/core.receipt.md`) sealing a generated Rust core against `Spec.v`.
//!
//! A receipt records the crate name, the single `instance` from `rocq/core.txt`, the verified
//! `cases` and `lemmas` counts, and the SHA-256 of every input it rests on. It is current only
//! when its trailing `Content:` hash matches, every sealed input matches the checkout, no
//! `<crate>/build.rs` or `build = ...` key exists, and its sibling `rocq/rocq.receipt.md` is
//! current.

mod cluster_directives;
mod compare;
mod core_config;
mod toml_build;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::types::crate_receipt::Key;
use crate::utils::hash::{core_sha256, files_below, posix_relative, sha256_of};
use crate::utils::paths::{join, shown};
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::{read_text, write_whole};
use crate::{Kind, NamedLine, ReceiptError, Record, RocqProof, RocqSource, SpecPaths};

pub use cluster_directives::{SearchMode, StillMode};
pub(crate) use compare::crate_build_problems;
pub use core_config::CoreConfig;
pub(crate) use toml_build::{parse_table_header, split_key_path, split_toml_kv, strip_toml_line};

/// The list of planted core errors the core gate refuses, from the root.
pub const RUST: &str = "conformance/refused/rust.txt";

/// The checkout inputs sealed into a `rocq/core.receipt.md`, captured before verification runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreSnapshot {
    config: CoreConfig,
    sources: BTreeMap<Key, String>,
    crate_folder: PathBuf,
}

impl CoreSnapshot {
    /// The parsed `rocq/core.txt` configuration.
    #[must_use]
    pub const fn config(&self) -> &CoreConfig {
        &self.config
    }

    /// The sealed source hashes, ordered by `(Kind, name)`.
    #[must_use]
    pub const fn sources(&self) -> &BTreeMap<Key, String> {
        &self.sources
    }

    /// The resolved folder of the generated core crate.
    #[must_use]
    pub fn crate_folder(&self) -> &Path {
        &self.crate_folder
    }

    /// Formats and seals the receipt markdown for `title` with verified `cases` and `lemmas`.
    pub fn seal(&self, title: &str, cases: u64, lemmas: u64) -> Result<String, ReceiptError> {
        let sources: String = self
            .sources
            .iter()
            .map(|((kind, name), value)| format!("{}\n", NamedLine::new(*kind, name, value)))
            .collect();
        let body = format!(
            "# Rocq core receipt of `{title}`\n\n\
             The Rocq core gate writes this file after verifying the generated Rust core against \
             `Spec.v`. `ultrastate_receipts check` compares it with the checkout.\n\n\
             ## Result\n\n\
             - Crate: `{}`\n\
             - Instance: `{}`\n\
             - Cases: `{cases}`\n\
             - Lemmas: `{lemmas}`\n\n\
             ## Sources\n\n\
             {sources}\n",
            self.config.crate_name(),
            self.config.instance(),
        );
        Record::seal(&body)
    }
}

/// The Rocq core receipt of one specification folder that holds `rocq/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreReceipt {
    example: PathBuf,
    root: PathBuf,
    library: Option<PathBuf>,
}

impl CoreReceipt {
    /// The name of the proof folder holding `core.txt` and `core.receipt.md`.
    pub const FOLDER: &'static str = "rocq";
    /// The receipt file name inside `rocq/`.
    pub const RECORD: &'static str = "core.receipt.md";
    /// The core configuration file name inside `rocq/`.
    pub const CONFIG: &'static str = "core.txt";
    /// The folder of the shared `UltraStep` library from the root, where no `--library` is given.
    pub const STEP_LIBRARY: &'static str = "rocq/step";
    /// The folder of hand-written core lemma overrides inside `rocq/`.
    pub const HAND_FOLDER: &'static str = "core/hand";

    /// The core receipt for `example` in checkout `root`, using `library` for `UltraState` (and
    /// its sibling `step/` directory for `UltraStep`) when given.
    #[must_use]
    pub fn new(example: impl Into<PathBuf>, root: &Path, library: Option<&Path>) -> Self {
        Self {
            example: example.into(),
            root: root.to_path_buf(),
            library: library.map(|folder| folder.canonicalize().unwrap_or(folder.to_path_buf())),
        }
    }

    /// The core receipt whose file is `file`; `None` unless `file` is `<example>/rocq/core.receipt.md`.
    #[must_use]
    pub fn of_record(file: &Path, root: &Path, library: Option<&Path>) -> Option<Self> {
        let folder = file.parent()?;
        let named = file.file_name()? == Self::RECORD && folder.file_name()? == Self::FOLDER;
        named.then(|| Self::new(folder.parent().unwrap_or(root), root, library))
    }

    /// The specification folder holding `rocq/`.
    #[must_use]
    pub fn example(&self) -> &Path {
        &self.example
    }

    /// The checkout root.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The `rocq/` folder, present or not.
    #[must_use]
    pub fn folder(&self) -> PathBuf {
        join(&self.example, Self::FOLDER)
    }

    /// The `rocq/core.receipt.md` path, present or not.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        self.folder().join(Self::RECORD)
    }

    /// The `rocq/core.txt` path, present or not.
    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.folder().join(Self::CONFIG)
    }

    /// The shared `UltraState` library folder, present or not.
    #[must_use]
    pub fn library(&self) -> PathBuf {
        match &self.library {
            Some(library) => library.clone(),
            None => join(&self.root, RocqProof::LIBRARY),
        }
    }

    /// The sibling `step/` folder when `--library` names a `lib/` directory or has a sibling
    /// `step/` directory; otherwise `<root>/rocq/step`.
    #[must_use]
    pub fn step_library(&self) -> PathBuf {
        if let Some(library) = &self.library {
            if let Some(parent) = library.parent() {
                let sibling = parent.join("step");
                if sibling.is_dir() || library.file_name().is_some_and(|name| name == "lib") {
                    return sibling;
                }
            }
        }
        join(&self.root, Self::STEP_LIBRARY)
    }

    /// The sibling Rocq proof record for this specification.
    #[must_use]
    pub fn rocq_proof(&self) -> RocqProof {
        RocqProof::new(&self.example, &self.root, self.library.as_deref())
    }

    /// Reads and parses `rocq/core.txt`.
    pub fn read_config(&self) -> Result<CoreConfig, ReceiptError> {
        let text = read_text(&self.config_file())?;
        CoreConfig::parse(&text)
    }

    /// Resolves `<SpecPaths::out()>/<crate_name>` when `config.path` is present, else
    /// `<example>/out/<crate_name>`.
    pub fn crate_folder(&self, crate_name: &str) -> Result<PathBuf, ReceiptError> {
        if self.example.join(SpecPaths::FILE).is_file() {
            Ok(SpecPaths::read(&self.example)?.out().join(crate_name))
        } else {
            Ok(join(&self.example, format!("out/{crate_name}")))
        }
    }

    /// Captures the SHA-256 of every input sealed by `rocq/core.receipt.md`.
    pub fn snapshot(&self) -> Result<CoreSnapshot, ReceiptError> {
        let config = self.read_config()?;
        let crate_folder = self.crate_folder(config.crate_name())?;
        let Some(core_hash) = core_sha256(&crate_folder)? else {
            return Err(ReceiptError::invalid(format!(
                "the checkout has no Core `{}`",
                config.crate_name()
            )));
        };
        let mut sources = BTreeMap::new();
        let _core = sources.insert((Kind::Core, config.crate_name().to_owned()), core_hash);
        let _rocq = sources.insert((Kind::Version, "rocq".to_owned()), rocq_pin(&self.root)?);

        let source = self.rocq_proof().source()?;
        let spec_rel = match source {
            RocqSource::Rocq => "Spec.v",
            RocqSource::Tla => "out/Spec.v",
        };
        let folder = self.folder();
        let fixed = [
            (Kind::Proof, Self::CONFIG, folder.join(Self::CONFIG)),
            (Kind::Proof, spec_rel, join(&folder, spec_rel)),
            (
                Kind::Axioms,
                RocqProof::AXIOMS,
                join(&self.root, RocqProof::AXIOMS),
            ),
            (Kind::RefusedErrors, RUST, join(&self.root, RUST)),
        ];
        for (kind, name, file) in fixed {
            insert_file_hash(&mut sources, kind, name, &file)?;
        }

        let hand_dir = join(&folder, Self::HAND_FOLDER);
        for rel in rocq_files_in(&hand_dir)? {
            let name = format!("{}/{rel}", Self::HAND_FOLDER);
            insert_file_hash(&mut sources, Kind::Proof, &name, &join(&hand_dir, &rel))?;
        }
        insert_library_hashes(&mut sources, "lib", &self.library(), self.library.is_some())?;
        insert_library_hashes(
            &mut sources,
            "step",
            &self.step_library(),
            self.library.is_some(),
        )?;

        Ok(CoreSnapshot {
            config,
            sources,
            crate_folder,
        })
    }

    /// Formats and seals `rocq/core.receipt.md` from the current checkout, refusing a crate with
    /// `build.rs` or `build = ...` in `Cargo.toml`.
    pub fn seal(&self, cases: u64, lemmas: u64) -> Result<String, ReceiptError> {
        let snapshot = self.snapshot()?;
        let problems =
            crate_build_problems(snapshot.crate_folder(), snapshot.config().crate_name())?;
        if !problems.is_empty() {
            return Err(ReceiptError::invalid(problems.join("; ")));
        }
        snapshot.seal(&self.title(), cases, lemmas)
    }

    /// Seals and atomically writes `rocq/core.receipt.md`.
    pub fn write(&self, cases: u64, lemmas: u64) -> Result<(), ReceiptError> {
        let text = self.seal(cases, lemmas)?;
        write_whole(&self.file(), text.as_bytes())
    }

    /// Seals and atomically writes `rocq/core.receipt.md` from a pre-verified `snapshot` without
    /// re-snapshotting.
    pub(crate) fn write_snapshot(
        &self,
        snapshot: &CoreSnapshot,
        cases: u64,
        lemmas: u64,
    ) -> Result<(), ReceiptError> {
        let problems =
            crate_build_problems(snapshot.crate_folder(), snapshot.config().crate_name())?;
        if !problems.is_empty() {
            return Err(ReceiptError::invalid(problems.join("; ")));
        }
        let text = snapshot.seal(&self.title(), cases, lemmas)?;
        write_whole(&self.file(), text.as_bytes())
    }

    /// The example path shown in the receipt title.
    fn title(&self) -> String {
        match shown(&self.example, &self.root) {
            path if path.is_empty() => ".".to_owned(),
            path => path,
        }
    }
}

/// Inserts the SHA-256 of `file` under `(kind, name)`, or errors if `file` is missing.
pub(crate) fn insert_file_hash(
    sources: &mut BTreeMap<Key, String>,
    kind: Kind,
    name: &str,
    file: &Path,
) -> Result<(), ReceiptError> {
    let Some(value) = sha256_of(file)? else {
        return Err(ReceiptError::invalid(format!(
            "the checkout has no {kind} `{name}`"
        )));
    };
    let _prev = sources.insert((kind, name.to_owned()), value);
    Ok(())
}

/// Inserts SHA-256 hashes for every `.v` file under `dir` prefixed with `<prefix>/`.
pub(crate) fn insert_library_hashes(
    sources: &mut BTreeMap<Key, String>,
    prefix: &str,
    dir: &Path,
    explicit: bool,
) -> Result<(), ReceiptError> {
    if !dir.is_dir() {
        let shown = dir.display();
        let why = if explicit {
            format!("no shared Rocq {prefix} library: {shown} is no folder")
        } else {
            format!(
                "no shared Rocq {prefix} library: {shown} is no folder, and no --library names one"
            )
        };
        return Err(ReceiptError::invalid(why));
    }
    for rel in rocq_files_in(dir)? {
        let name = format!("{prefix}/{rel}");
        insert_file_hash(sources, Kind::Library, &name, &join(dir, &rel))?;
    }
    Ok(())
}

/// Sorted relative paths of every `.v` file below `folder` (empty if `folder` does not exist).
pub(crate) fn rocq_files_in(folder: &Path) -> Result<Vec<String>, ReceiptError> {
    let mut found: Vec<String> = files_below(folder)?
        .iter()
        .map(|file| posix_relative(file, folder))
        .filter(|path| path.ends_with(".v"))
        .collect();
    found.sort();
    Ok(found)
}
