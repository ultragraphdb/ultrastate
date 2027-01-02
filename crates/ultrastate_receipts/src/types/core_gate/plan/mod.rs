// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Reads generated lemma files from `--files DIR` and optional overrides from `rocq/core/hand/`,
//! extracting the generated lemma statements as contracts that `hand/` overrides cannot weaken.

mod contract;
mod parse_v;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::printed_core::PrintedCoreSpec;
use crate::utils::hash::{files_below, posix_relative};
use contract::{extract_domain_node_bounds, parse_arm_contract};
use parse_v::extract_lemmas;

pub(crate) use contract::{ArmContract, FieldBounds};
pub(crate) use parse_v::ExtractedLemma;

/// Final lemma file contents (with `hand/` applied) paired with generated-only contracts.
#[derive(Clone, Debug)]
pub(crate) struct CorePlan {
    files: BTreeMap<String, Vec<u8>>,
    domain_read_lemmas: Vec<ExtractedLemma>,
    step_index_lemmas: Vec<ExtractedLemma>,
    domain_bounds: BTreeMap<String, FieldBounds>,
    arm_contracts: BTreeMap<String, ArmContract>,
}

impl CorePlan {
    /// Loads lemma files from `files_dir` (checking `<files_dir>/lemmas/` first, else
    /// `<files_dir>` when `Names.v` lies inside it), extracts contracts from the generated text
    /// before applying `hand_dir` overrides, and verifies bounds consistency against
    /// `Domain_read_Node`.
    pub(crate) fn load(
        files_dir: &Path,
        hand_dir: &Path,
        spec: &PrintedCoreSpec,
    ) -> Result<Self, String> {
        let lemmas_dir = resolve_lemmas_dir(files_dir)?;
        let generated = read_v_files(&lemmas_dir)?;
        check_no_reserved_files(&generated, spec, "--files DIR/lemmas")?;
        for required in ["Names.v", "Step_closed.v", "Domain_read.v", "Step_index.v"] {
            if !generated.contains_key(required) {
                return Err(format!(
                    "missing generated lemma file `{required}` in {}",
                    lemmas_dir.display()
                ));
            }
        }
        let domain_read_lemmas = extract_lemmas(&text_of(&generated, "Domain_read.v")?)?;
        let step_index_lemmas = extract_lemmas(&text_of(&generated, "Step_index.v")?)?;
        if domain_read_lemmas.is_empty() {
            return Err("generated `Domain_read.v` declares no lemmas".to_owned());
        }
        if step_index_lemmas.is_empty() {
            return Err("generated `Step_index.v` declares no lemmas".to_owned());
        }
        let domain_bounds = extract_domain_node_bounds(&domain_read_lemmas, spec)?;
        let mut arm_contracts = BTreeMap::new();
        for variant in spec.event_variants() {
            let arm = variant.name();
            let reads_text = text_of(&generated, &format!("Step_reads_{arm}.v"))?;
            let cover_text = text_of(&generated, &format!("Cover_{arm}.v"))?;
            let contract = parse_arm_contract(arm, &reads_text, &cover_text, spec, &domain_bounds)?;
            let _prev = arm_contracts.insert(arm.to_owned(), contract);
        }

        let mut files = generated;
        apply_hand_overrides(&mut files, hand_dir, spec)?;
        Ok(Self {
            files,
            domain_read_lemmas,
            step_index_lemmas,
            domain_bounds,
            arm_contracts,
        })
    }

    pub(crate) fn files(&self) -> &BTreeMap<String, Vec<u8>> {
        &self.files
    }

    pub(crate) fn domain_read_lemmas(&self) -> &[ExtractedLemma] {
        &self.domain_read_lemmas
    }

    pub(crate) fn step_index_lemmas(&self) -> &[ExtractedLemma] {
        &self.step_index_lemmas
    }

    pub(crate) fn domain_bounds(&self) -> &BTreeMap<String, FieldBounds> {
        &self.domain_bounds
    }

    pub(crate) fn arm_contracts(&self) -> &BTreeMap<String, ArmContract> {
        &self.arm_contracts
    }
}

fn resolve_lemmas_dir(files_dir: &Path) -> Result<PathBuf, String> {
    let nested = files_dir.join("lemmas");
    if nested.is_dir() {
        return Ok(nested);
    }
    if files_dir.join("Names.v").is_file() {
        return Ok(files_dir.to_path_buf());
    }
    Err(format!(
        "no `lemmas/` folder or `Names.v` found under {}",
        files_dir.display()
    ))
}

fn read_v_files(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let mut out = BTreeMap::new();
    for path in files_below(dir).map_err(|err| err.to_string())? {
        let rel = posix_relative(&path, dir);
        if !rel.ends_with(".v") {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        let _prev = out.insert(rel, bytes);
    }
    Ok(out)
}

fn check_no_reserved_files(
    files: &BTreeMap<String, Vec<u8>>,
    spec: &PrintedCoreSpec,
    source: &str,
) -> Result<(), String> {
    let mut seen_lower = std::collections::BTreeSet::new();
    for rel in files.keys() {
        let lower = rel.to_ascii_lowercase();
        if !seen_lower.insert(lower.clone()) {
            return Err(format!("{source} contains case-colliding file `{rel}`"));
        }
        if lower == "spec.v"
            || lower == "lib.v"
            || lower == "init.v"
            || spec
                .event_variants()
                .iter()
                .any(|v| lower == format!("cases_{}.v", v.name()).to_ascii_lowercase())
        {
            return Err(format!(
                "{source}/{rel} cannot override a specification or case file"
            ));
        }
    }
    Ok(())
}

fn apply_hand_overrides(
    files: &mut BTreeMap<String, Vec<u8>>,
    hand_dir: &Path,
    spec: &PrintedCoreSpec,
) -> Result<(), String> {
    if !hand_dir.is_dir() {
        return Ok(());
    }
    let hand = read_v_files(hand_dir)?;
    check_no_reserved_files(&hand, spec, "rocq/core/hand")?;
    for (rel, bytes) in hand {
        let _prev = files.insert(rel, bytes);
    }
    Ok(())
}

fn text_of(files: &BTreeMap<String, Vec<u8>>, name: &str) -> Result<String, String> {
    let bytes = files
        .get(name)
        .ok_or_else(|| format!("missing generated lemma file `{name}`"))?;
    String::from_utf8(bytes.clone()).map_err(|err| format!("{name} is not UTF-8: {err}"))
}
