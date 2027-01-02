// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A Rocq cluster receipt (`rocq/cluster.receipt.md`) sealing a generated Rust cluster's
//! exploration and covering proofs against `Spec.v`, `Exec.v`, and `core.receipt.md`.

mod compare;
mod result;

use result::{search_label, sweep_has_sec, validate_result};
pub use result::{ClusterResult, PropertyStatus};

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::types::core_receipt::{
    crate_build_problems, insert_file_hash, insert_library_hashes, rocq_files_in,
};
use crate::types::crate_receipt::Key;
use crate::utils::hash::core_sha256;
use crate::utils::paths::{join, shown};
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::write_whole;
use crate::{
    CoreConfig, CoreReceipt, Kind, NamedLine, ReceiptError, Record, RocqProof, RocqSource,
};

/// The list of planted cluster, covering, and state-comparison errors the cluster gate refuses.
pub const CLUSTER: &str = "conformance/refused/cluster.txt";

/// The checkout inputs sealed into a `rocq/cluster.receipt.md`, captured before verification runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterSnapshot {
    config: CoreConfig,
    sources: BTreeMap<Key, String>,
    crate_folder: PathBuf,
}

impl ClusterSnapshot {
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

    /// Formats and seals the receipt markdown for `title` with verified `result`.
    pub fn seal(&self, title: &str, result: &ClusterResult) -> Result<String, ReceiptError> {
        let expected_search = self
            .config
            .search_mode()
            .ok_or_else(|| ReceiptError::invalid("core.txt does not declare a cluster"))?;
        validate_result(result, expected_search)?;
        let search = search_label(result.search());
        let conditions = result.conditions().unwrap_or("none");
        let properties: String = result
            .properties()
            .iter()
            .map(|(name, status)| format!("- {name}: `{status}`\n"))
            .collect();
        let sources: String = self
            .sources
            .iter()
            .map(|((kind, name), value)| format!("{}\n", NamedLine::new(*kind, name, value)))
            .collect();
        let body = format!(
            "# Rocq cluster receipt of `{title}`\n\n\
             The Rocq cluster gate writes this file after verifying the generated Rust cluster \
             against `Spec.v` and `Exec.v`. `ultrastate_receipts check` compares it with the \
             checkout.\n\n\
             ## Result\n\n\
             - Search: `{search}`\n\
             - Crate: `{}`\n\
             - Instance: `{}`\n\
             - StatesKept: `{}`\n\
             - StateFiles: `{}`\n\
             - Successors: `{}`\n\
             - Sweep: `{}`\n\
             - Conditions: `{conditions}`\n\n\
             ## Properties\n\n\
             {properties}\n\
             ## Sources\n\n\
             {sources}\n",
            self.config.crate_name(),
            self.config.instance(),
            result.states_kept(),
            result.state_files(),
            result.successors(),
            result.sweep(),
        );
        Record::seal(&body)
    }
}

/// The Rocq cluster receipt of one specification folder that holds `rocq/`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterReceipt {
    example: PathBuf,
    root: PathBuf,
    library: Option<PathBuf>,
}

impl ClusterReceipt {
    /// The name of the proof folder holding `core.txt` and `cluster.receipt.md`.
    pub const FOLDER: &'static str = "rocq";
    /// The receipt file name inside `rocq/`.
    pub const RECORD: &'static str = "cluster.receipt.md";
    /// The folder of the shared `UltraCluster` library from the root, where no `--library` is given.
    pub const CLUSTER_LIBRARY: &'static str = "rocq/cluster";
    /// The folder of hand-written covering lemma overrides inside `rocq/`.
    pub const HAND_FOLDER: &'static str = "cluster/hand";

    /// The cluster receipt for `example` in checkout `root`, using `library` for `UltraState`
    /// (and its sibling `step/` and `cluster/` directories) when given.
    #[must_use]
    pub fn new(example: impl Into<PathBuf>, root: &Path, library: Option<&Path>) -> Self {
        Self {
            example: example.into(),
            root: root.to_path_buf(),
            library: library.map(|folder| folder.canonicalize().unwrap_or(folder.to_path_buf())),
        }
    }

    /// The cluster receipt whose file is `file`; `None` unless `file` is
    /// `<example>/rocq/cluster.receipt.md`.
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

    /// The `rocq/cluster.receipt.md` path, present or not.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        self.folder().join(Self::RECORD)
    }

    /// The `rocq/core.txt` path, present or not.
    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.folder().join(CoreReceipt::CONFIG)
    }

    /// The shared `UltraState` library folder, present or not.
    #[must_use]
    pub fn library(&self) -> PathBuf {
        self.core_receipt().library()
    }

    /// The sibling `step/` folder when `--library` names a `lib/` directory or has a sibling
    /// `step/` directory; otherwise `<root>/rocq/step`.
    #[must_use]
    pub fn step_library(&self) -> PathBuf {
        self.core_receipt().step_library()
    }

    /// The sibling `cluster/` folder when `--library` names a `lib/` directory or has a sibling
    /// `cluster/` directory; otherwise `<root>/rocq/cluster`.
    #[must_use]
    pub fn cluster_library(&self) -> PathBuf {
        if let Some(library) = &self.library {
            if let Some(parent) = library.parent() {
                let sibling = parent.join("cluster");
                if sibling.is_dir() || library.file_name().is_some_and(|name| name == "lib") {
                    return sibling;
                }
            }
        }
        join(&self.root, Self::CLUSTER_LIBRARY)
    }

    /// The sibling Rocq proof record for this specification.
    #[must_use]
    pub fn rocq_proof(&self) -> RocqProof {
        RocqProof::new(&self.example, &self.root, self.library.as_deref())
    }

    /// The sibling Rocq core receipt for this specification.
    #[must_use]
    pub fn core_receipt(&self) -> CoreReceipt {
        CoreReceipt::new(&self.example, &self.root, self.library.as_deref())
    }

    /// Reads and parses `rocq/core.txt`.
    pub fn read_config(&self) -> Result<CoreConfig, ReceiptError> {
        self.core_receipt().read_config()
    }

    /// Resolves `<SpecPaths::out()>/<crate_name>` when `config.path` is present, else
    /// `<example>/out/<crate_name>`.
    pub fn crate_folder(&self, crate_name: &str) -> Result<PathBuf, ReceiptError> {
        self.core_receipt().crate_folder(crate_name)
    }

    /// Captures the SHA-256 of every input sealed by `rocq/cluster.receipt.md`.
    pub fn snapshot(&self) -> Result<ClusterSnapshot, ReceiptError> {
        let config = self.read_config()?;
        if config.search_mode().is_none() {
            return Err(ReceiptError::invalid("core.txt does not declare a cluster"));
        }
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

        let (spec_rel, exec_rel) = match self.rocq_proof().source()? {
            RocqSource::Rocq => ("Spec.v", "Exec.v"),
            RocqSource::Tla => ("out/Spec.v", "out/Exec.v"),
        };
        let folder = self.folder();
        for (kind, name, file) in [
            (
                Kind::Proof,
                CoreReceipt::CONFIG,
                folder.join(CoreReceipt::CONFIG),
            ),
            (Kind::Proof, RocqProof::LIST, folder.join(RocqProof::LIST)),
            (Kind::Proof, spec_rel, join(&folder, spec_rel)),
            (Kind::Proof, exec_rel, join(&folder, exec_rel)),
            (
                Kind::Axioms,
                RocqProof::AXIOMS,
                join(&self.root, RocqProof::AXIOMS),
            ),
            (Kind::RefusedErrors, CLUSTER, join(&self.root, CLUSTER)),
        ] {
            insert_file_hash(&mut sources, kind, name, &file)?;
        }

        let hand_dir = join(&folder, Self::HAND_FOLDER);
        for rel in rocq_files_in(&hand_dir)? {
            let name = format!("{}/{rel}", Self::HAND_FOLDER);
            insert_file_hash(&mut sources, Kind::Proof, &name, &join(&hand_dir, &rel))?;
        }
        let explicit = self.library.is_some();
        insert_library_hashes(&mut sources, "lib", &self.library(), explicit)?;
        insert_library_hashes(&mut sources, "step", &self.step_library(), explicit)?;
        insert_library_hashes(&mut sources, "cluster", &self.cluster_library(), explicit)?;

        Ok(ClusterSnapshot {
            config,
            sources,
            crate_folder,
        })
    }

    /// Formats and seals `rocq/cluster.receipt.md` from the current checkout.
    pub fn seal(&self, result: &ClusterResult) -> Result<String, ReceiptError> {
        let snapshot = self.snapshot()?;
        self.seal_snapshot(&snapshot, result)
    }

    /// Seals and atomically writes `rocq/cluster.receipt.md`.
    pub fn write(&self, result: &ClusterResult) -> Result<(), ReceiptError> {
        let text = self.seal(result)?;
        write_whole(&self.file(), text.as_bytes())
    }

    /// Seals and atomically writes `rocq/cluster.receipt.md` from a pre-verified snapshot.
    pub(crate) fn write_snapshot(
        &self,
        snapshot: &ClusterSnapshot,
        result: &ClusterResult,
    ) -> Result<(), ReceiptError> {
        let text = self.seal_snapshot(snapshot, result)?;
        write_whole(&self.file(), text.as_bytes())
    }

    fn seal_snapshot(
        &self,
        snapshot: &ClusterSnapshot,
        result: &ClusterResult,
    ) -> Result<String, ReceiptError> {
        let problems =
            crate_build_problems(snapshot.crate_folder(), snapshot.config().crate_name())?;
        if !problems.is_empty() {
            return Err(ReceiptError::invalid(problems.join("; ")));
        }
        snapshot.seal(&self.title(), result)
    }

    fn title(&self) -> String {
        match shown(&self.example, &self.root) {
            path if path.is_empty() => ".".to_owned(),
            path => path,
        }
    }
}
