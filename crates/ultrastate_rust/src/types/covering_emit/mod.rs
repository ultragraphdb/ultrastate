// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `<dir>/covering/` `UltraCluster` covering lemma files and `files.txt`.

mod gallina_print;
mod names_covers;
mod order_node_eq;
mod steps_props;

use std::collections::BTreeMap;
use std::path::Path;

use names_covers::{emit_covers_v, emit_names_v, ensure_valid_history_count};
use order_node_eq::{emit_node_eq_arm_v, emit_node_eq_v, emit_order_v};
use steps_props::{emit_covered_v, emit_next_v, emit_still_v, emit_take_v};

use crate::{
    ClusterSchema, CoreDomains, CoreList, CoreShape, PrintedCluster, PrintedSpec, RustGenError,
    SearchMode, StillMode,
};

pub(super) const HEADER: &str = "(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.\n\
 * \n\
 * Licensed under the Apache License, Version 2.0 (the \"License\").\n\
 * SPDX-License-Identifier: Apache-2.0\n\
 *)\n";

/// Generated covering lemma files (including `files.txt`) keyed by filename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoveringFiles {
    order: Vec<String>,
    files: BTreeMap<String, String>,
}

impl CoveringFiles {
    /// Ordered list of `.v` filenames written into `files.txt`.
    #[must_use]
    pub fn order(&self) -> &[String] {
        &self.order
    }

    /// Map of filename (including `"files.txt"`) to file contents.
    #[must_use]
    pub const fn files(&self) -> &BTreeMap<String, String> {
        &self.files
    }
}

/// Emits all `UltraCluster` covering lemma files for a `search covering` cluster specification.
///
/// # Errors
/// Returns [`RustGenError`] if `search covering` is not active, `still` is missing or
/// `still invariant`, no history variable exists, or a declared `covered` property is unknown.
pub fn emit_covering(
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
) -> Result<CoveringFiles, RustGenError> {
    if core_list.cluster().search_mode() != Some(SearchMode::Covering) {
        return Err(RustGenError::at(
            "core.txt",
            "covering lemmas require `search covering`",
        ));
    }
    ensure_valid_history_count(schema)?;
    let still_mode = core_list.cluster().still_mode().ok_or_else(|| {
        RustGenError::at(
            "core.txt",
            "`search covering` requires a `still proved` or `still computed` line",
        )
    })?;
    if let StillMode::Invariant(name) = still_mode {
        return Err(RustGenError::at(
            "core.txt",
            format!("`still invariant {name}` is refused: covering search does not show kept states reachable"),
        ));
    }
    let mut order = Vec::new();
    let mut files = BTreeMap::new();
    let mut push = |name: String, text: String| {
        order.push(name.clone());
        let _prev = files.insert(name, text);
    };
    push(
        "Names.v".to_owned(),
        emit_names_v(spec, cluster, shape, domains, schema),
    );
    push("Covers.v".to_owned(), emit_covers_v(schema, cluster));
    push("Order.v".to_owned(), emit_order_v());
    for v in shape.event().variants() {
        let arm = v.name();
        push(
            format!("NodeEq_{arm}.v"),
            emit_node_eq_arm_v(shape, domains, arm),
        );
    }
    push("NodeEq.v".to_owned(), emit_node_eq_v(shape));
    push("Take.v".to_owned(), emit_take_v(schema, cluster));
    push("Next.v".to_owned(), emit_next_v(schema));
    push("Still.v".to_owned(), emit_still_v(schema, still_mode));
    for prop_name in core_list.cluster().covered() {
        let prop = schema
            .properties()
            .iter()
            .find(|p| p.name() == prop_name)
            .ok_or_else(|| {
                RustGenError::at(
                    "core.txt",
                    format!("`covered {prop_name}` is not declared as a property in `proof.txt`"),
                )
            })?;
        push(
            format!("Covered_{prop_name}.v"),
            emit_covered_v(prop, cluster, shape, domains),
        );
    }
    let files_txt = format!("{}\n", order.join("\n"));
    let _ft = files.insert("files.txt".to_owned(), files_txt);
    Ok(CoveringFiles { order, files })
}

/// Writes covering lemma files into `<files_dir>/covering/` without modifying
/// `rocq/cluster/hand/`.
///
/// # Errors
/// Returns [`RustGenError`] if creating the directory or writing any file fails.
pub fn write_covering_to_dir(
    files_dir: &Path,
    covering: &CoveringFiles,
) -> Result<(), RustGenError> {
    let dir = files_dir.join("covering");
    std::fs::create_dir_all(&dir)
        .map_err(|e| RustGenError::at(dir.display().to_string(), e.to_string()))?;
    for (name, content) in covering.files() {
        let path = dir.join(name);
        std::fs::write(&path, content)
            .map_err(|e| RustGenError::at(path.display().to_string(), e.to_string()))?;
    }
    Ok(())
}

/// Compares generated covering files against `<files_dir>/covering/` without writing to disk.
///
/// # Errors
/// Returns [`RustGenError`] if any file is missing, modified, or unexpectedly extra.
pub fn check_covering_on_disk(
    files_dir: &Path,
    covering: &CoveringFiles,
) -> Result<(), RustGenError> {
    let dir = files_dir.join("covering");
    for (name, expected) in covering.files() {
        let path = dir.join(name);
        let actual = std::fs::read_to_string(&path).map_err(|_| {
            RustGenError::at(
                path.display().to_string(),
                "generated covering file is missing on disk",
            )
        })?;
        if actual != *expected {
            return Err(RustGenError::at(
                path.display().to_string(),
                "generated covering file differs from disk (--check)",
            ));
        }
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let fname = entry.file_name().to_string_lossy().into_owned();
            if (fname.ends_with(".v") || fname == "files.txt")
                && !covering.files().contains_key(&fname)
            {
                return Err(RustGenError::at(
                    entry.path().display().to_string(),
                    "stale unexpected covering file on disk (--check)",
                ));
            }
        }
    }
    Ok(())
}
