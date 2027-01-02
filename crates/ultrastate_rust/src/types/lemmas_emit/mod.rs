// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `UltraStep` lemma files (`Names.v`, `Step_reads_<Arm>.v`, `Step_closed.v`,
//! `Domain_read.v`, `Step_index.v`, and `Cover_<Arm>.v`) into `<files_dir>/lemmas/`.

mod cover;
mod cover_keys;
mod domain_read;
pub(crate) mod helpers;
mod names;
mod names_arms;
mod step_closed;
mod step_index;
mod step_reads;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::{ArmCasePlan, CoreDomains, CoreShape, PrintedSpec, RustGenError};

pub(crate) use domain_read::validate_event_set_subset_of;

/// Generates all `UltraStep` lemma `.v` files keyed by filename (e.g. `"Names.v"`).
///
/// # Errors
/// Returns [`RustGenError`] if any required `Node`/`Event` domain is missing or unsupported.
pub fn emit_lemmas(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    plans: &[ArmCasePlan],
) -> Result<BTreeMap<String, String>, RustGenError> {
    validate_event_set_subset_of(spec, shape, domains)?;
    let mut files = BTreeMap::new();
    let _n = files.insert(
        "Names.v".to_owned(),
        names::emit_names_v(spec, shape, domains, expected_reads, plans)?,
    );
    for plan in plans {
        let arm = plan.arm();
        let reads = expected_reads
            .get(arm)
            .ok_or_else(|| RustGenError::at(arm, "missing expected read set"))?;
        let _r = files.insert(
            format!("Step_reads_{arm}.v"),
            step_reads::emit_step_reads_v(shape, domains, arm, reads)?,
        );
        let _c = files.insert(
            format!("Cover_{arm}.v"),
            cover::emit_cover_v(spec, shape, domains, plan, reads)?,
        );
    }
    let _sc = files.insert(
        "Step_closed.v".to_owned(),
        step_closed::emit_step_closed_v(shape, domains)?,
    );
    let _dr = files.insert(
        "Domain_read.v".to_owned(),
        domain_read::emit_domain_read_v(spec, shape, domains)?,
    );
    let _si = files.insert(
        "Step_index.v".to_owned(),
        step_index::emit_step_index_v(shape, domains)?,
    );
    Ok(files)
}

/// Writes generated lemma files into `<files_dir>/lemmas/` without touching any
/// `<rocq_folder>/core/hand/<File>.v` files.
///
/// # Errors
/// Returns [`RustGenError`] if creating `<files_dir>/lemmas/` or writing any file fails.
pub fn write_lemmas_to_dir(
    files_dir: &Path,
    lemmas: &BTreeMap<String, String>,
) -> Result<(), RustGenError> {
    let dir = files_dir.join("lemmas");
    std::fs::create_dir_all(&dir)
        .map_err(|e| RustGenError::at(dir.display().to_string(), e.to_string()))?;
    for (name, content) in lemmas {
        let path = dir.join(name);
        std::fs::write(&path, content)
            .map_err(|e| RustGenError::at(path.display().to_string(), e.to_string()))?;
    }
    Ok(())
}

/// Compares generated lemma files against `<files_dir>/lemmas/` without modifying disk,
/// refusing missing, modified, or unexpected extra `.v` files.
///
/// # Errors
/// Returns [`RustGenError`] naming the first missing, differing, or stale lemma file.
pub fn check_lemmas_on_disk(
    files_dir: &Path,
    lemmas: &BTreeMap<String, String>,
) -> Result<(), RustGenError> {
    let dir = files_dir.join("lemmas");
    for (name, expected) in lemmas {
        let path = dir.join(name);
        let actual = std::fs::read_to_string(&path).map_err(|_| {
            RustGenError::at(
                path.display().to_string(),
                "generated lemma file is missing on disk",
            )
        })?;
        if actual != *expected {
            return Err(RustGenError::at(
                path.display().to_string(),
                "generated lemma file differs from disk (--check)",
            ));
        }
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if file_name.ends_with(".v") && !lemmas.contains_key(&file_name) {
                return Err(RustGenError::at(
                    entry.path().display().to_string(),
                    "stale unexpected lemma file on disk (--check)",
                ));
            }
        }
    }
    Ok(())
}
