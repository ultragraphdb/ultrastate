// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Resolves specification folders and `fixture.txt` folders for `ClusterGate`.

mod overlay;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use overlay::{
    collect_fixture_layers, load_covering_from_dir, parse_covering_map, read_v_map,
    resolve_covering_dir, resolve_fixture_spec_exec, resolve_text_v_path,
};

use crate::{
    ClusterReceipt, CoreConfig, CoreReceipt, ProofList, ReceiptError, RocqProof, RocqSource,
};

/// Resolved inputs for a single `ClusterGate` covering or states run.
#[derive(Clone, Debug)]
pub(super) struct ClusterInput {
    config: CoreConfig,
    proof_list: Option<ProofList>,
    spec_path: PathBuf,
    exec_path: PathBuf,
    covering_files: BTreeMap<String, Vec<u8>>,
    covering_order: Vec<String>,
    hand_files: BTreeMap<String, Vec<u8>>,
    text_v_path: Option<PathBuf>,
    prewritten_states: BTreeMap<String, Vec<u8>>,
    crate_folder: Option<PathBuf>,
}

impl ClusterInput {
    pub(super) fn load(
        root: &Path,
        folder: &Path,
        library: Option<&Path>,
        files_dir: Option<&Path>,
        want_covering: bool,
    ) -> Result<Self, ReceiptError> {
        if folder.join("fixture.txt").is_file() {
            Self::load_fixture(root, folder, files_dir, want_covering)
        } else {
            Self::load_spec(root, folder, library, files_dir, want_covering)
        }
    }

    fn load_spec(
        root: &Path,
        folder: &Path,
        library: Option<&Path>,
        files_dir: Option<&Path>,
        want_covering: bool,
    ) -> Result<Self, ReceiptError> {
        let receipt = ClusterReceipt::new(folder, root, library);
        let config = receipt.read_config()?;
        let proof_list = Some(ProofList::read(&receipt.folder().join(RocqProof::LIST))?);
        let (spec_rel, exec_rel) = match receipt.rocq_proof().source()? {
            RocqSource::Rocq => ("Spec.v", "Exec.v"),
            RocqSource::Tla => ("out/Spec.v", "out/Exec.v"),
        };
        let spec_path = receipt.folder().join(spec_rel);
        let exec_path = receipt.folder().join(exec_rel);
        let hand_dir = receipt.folder().join(ClusterReceipt::HAND_FOLDER);
        let hand_files = read_v_map(&hand_dir)?;
        validate_hand_files(&hand_files)?;
        let (covering_order, covering_files) = if want_covering {
            let dir = files_dir
                .ok_or_else(|| ReceiptError::invalid("gate --covering requires --files DIR"))?;
            load_covering_from_dir(&resolve_covering_dir(dir)?)?
        } else {
            (Vec::new(), BTreeMap::new())
        };
        let text_v_path = files_dir.and_then(resolve_text_v_path);
        let crate_folder = Some(receipt.crate_folder(config.crate_name())?);
        Ok(Self {
            config,
            proof_list,
            spec_path,
            exec_path,
            covering_files,
            covering_order,
            hand_files,
            text_v_path,
            prewritten_states: BTreeMap::new(),
            crate_folder,
        })
    }

    fn load_fixture(
        root: &Path,
        folder: &Path,
        files_dir: Option<&Path>,
        want_covering: bool,
    ) -> Result<Self, ReceiptError> {
        let mut visited = BTreeSet::new();
        let mut overlay = overlay::FixtureOverlay::default();
        collect_fixture_layers(root, folder, &mut visited, &mut overlay)?;
        let config = parse_fixture_config(&overlay)?;
        let proof_list = parse_fixture_proof_list(&overlay)?;
        let (spec_path, exec_path) = resolve_fixture_spec_exec(root, &overlay)?;
        let parts = overlay.partition_files();
        let hand_files = parts.hand;
        let cov_raw = parts.covering;
        let states_raw = parts.states;
        validate_hand_files(&hand_files)?;
        let (covering_order, covering_files) = if want_covering {
            match files_dir {
                Some(dir) => load_covering_from_dir(&resolve_covering_dir(dir)?)?,
                None => parse_covering_map(&cov_raw)?,
            }
        } else {
            (Vec::new(), BTreeMap::new())
        };
        let prewritten_states =
            if states_raw.contains_key("states.txt") || states_raw.contains_key("Start.v") {
                states_raw
            } else {
                BTreeMap::new()
            };
        let text_v_path = files_dir
            .and_then(resolve_text_v_path)
            .or_else(|| overlay.states_text_v.clone());
        Ok(Self {
            config,
            proof_list,
            spec_path,
            exec_path,
            covering_files,
            covering_order,
            hand_files,
            text_v_path,
            prewritten_states,
            crate_folder: None,
        })
    }

    pub(super) const fn config(&self) -> &CoreConfig {
        &self.config
    }

    pub(super) const fn proof_list(&self) -> Option<&ProofList> {
        self.proof_list.as_ref()
    }

    pub(super) fn spec_path(&self) -> &Path {
        &self.spec_path
    }

    pub(super) fn exec_path(&self) -> &Path {
        &self.exec_path
    }

    pub(super) const fn covering_files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.covering_files
    }

    pub(super) fn covering_order(&self) -> &[String] {
        &self.covering_order
    }

    pub(super) const fn hand_files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.hand_files
    }

    pub(super) fn text_v_path(&self) -> Option<&Path> {
        self.text_v_path.as_deref()
    }

    pub(super) const fn prewritten_states(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.prewritten_states
    }

    pub(super) fn crate_folder(&self) -> Option<&Path> {
        self.crate_folder.as_deref()
    }
}

fn parse_fixture_config(overlay: &overlay::FixtureOverlay) -> Result<CoreConfig, ReceiptError> {
    let config_bytes = overlay
        .files
        .get(CoreReceipt::CONFIG)
        .ok_or_else(|| ReceiptError::invalid("fixture is missing `core.txt`"))?;
    let config_text = String::from_utf8(config_bytes.clone())
        .map_err(|_| ReceiptError::invalid("fixture `core.txt` is not UTF-8"))?;
    CoreConfig::parse(&config_text)
}

fn parse_fixture_proof_list(
    overlay: &overlay::FixtureOverlay,
) -> Result<Option<ProofList>, ReceiptError> {
    let Some(bytes) = overlay.files.get(RocqProof::LIST) else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes.clone())
        .map_err(|_| ReceiptError::invalid("fixture `proof.txt` is not UTF-8"))?;
    ProofList::parse(&text)
        .map(Some)
        .map_err(ReceiptError::invalid)
}

pub(super) fn validate_hand_files(
    hand_files: &BTreeMap<String, Vec<u8>>,
) -> Result<(), ReceiptError> {
    let mut seen_lower = BTreeSet::new();
    for name in hand_files.keys() {
        if name.contains('/') || name.contains('\\') || name.contains("..") || !name.ends_with(".v")
        {
            return Err(ReceiptError::invalid(format!(
                "invalid hand override file name `{name}` in `rocq/cluster/hand/`"
            )));
        }
        let lower = name.to_ascii_lowercase();
        if lower == "spec.v" || lower == "exec.v" {
            return Err(ReceiptError::invalid(format!(
                "rocq/cluster/hand/{name} cannot override `{name}`"
            )));
        }
        if !seen_lower.insert(lower) {
            return Err(ReceiptError::invalid(format!(
                "rocq/cluster/hand/ contains case-colliding duplicate `{name}`"
            )));
        }
    }
    Ok(())
}
