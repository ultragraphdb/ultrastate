// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Loads cluster `Spec.v` and `Exec.v` declarations via pinned `rocq`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::ast_items::{PrintedDef, PrintedSpec};
use super::process::{load_module_reachable, locate_names_in, WorkDir};
use super::tool::RocqTool;
use crate::{CoreList, RustGenError};

/// Cluster-level declarations loaded from `Spec.v` and `Exec.v` (plus `proof.txt` order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedCluster {
    spec_defs: PrintedSpec,
    exec_defs: PrintedSpec,
    properties_order: Vec<String>,
    decided_properties: Vec<String>,
    explored_properties: BTreeSet<String>,
    has_still_x: bool,
    spec_has_node_eqb: bool,
    exec_eqb_ok_types: BTreeSet<String>,
}

impl PrintedCluster {
    /// Transparent `Proof.Spec.*` definitions reachable from cluster roots.
    #[must_use]
    pub const fn spec_defs(&self) -> &PrintedSpec {
        &self.spec_defs
    }

    /// Transparent `Proof.Exec.*` definitions reachable from executable cluster roots.
    #[must_use]
    pub const fn exec_defs(&self) -> &PrintedSpec {
        &self.exec_defs
    }

    /// Property names declared in `proof.txt`, in exact file order.
    #[must_use]
    pub fn properties_order(&self) -> &[String] {
        &self.properties_order
    }

    /// Properties in `proof.txt` order that have `<Property>X` in `Exec.v`.
    #[must_use]
    pub fn decided_properties(&self) -> &[String] {
        &self.decided_properties
    }

    /// Properties having `<Property>_explored` in `Exec.v`.
    #[must_use]
    pub const fn explored_properties(&self) -> &BTreeSet<String> {
        &self.explored_properties
    }

    /// Whether both `Proof.Exec.stillX` and `Proof.Exec.stillX_ok` are present.
    #[must_use]
    pub const fn has_still_x(&self) -> bool {
        self.has_still_x
    }

    /// Whether `Node_eqb` is defined in `Spec.v` (rather than `Exec.v`).
    #[must_use]
    pub const fn spec_has_node_eqb(&self) -> bool {
        self.spec_has_node_eqb
    }

    /// Short type names whose `<Type>_eqb_ok` lemma exists in `Exec.v`.
    #[must_use]
    pub const fn exec_eqb_ok_types(&self) -> &BTreeSet<String> {
        &self.exec_eqb_ok_types
    }
}

pub(super) fn load_cluster(
    work: &WorkDir,
    tool: &RocqTool,
    rocq_folder: &Path,
    core_list: &CoreList,
    core_spec: &PrintedSpec,
) -> Result<Option<PrintedCluster>, RustGenError> {
    let has_state = !locate_names_in(work, tool, "Proof.Spec", &["State"])?.is_empty();
    if !has_state {
        if let Some(name) = core_list.cluster().cluster_name() {
            return Err(RustGenError::at(
                "State",
                format!("`cluster {name}` requires `State` in `Spec.v`"),
            ));
        }
        return Ok(None);
    }
    let exec_path = locate_exec(rocq_folder)?;
    work.compile_exec(tool, &exec_path)?;
    let properties_order = read_proof_properties(&rocq_folder.join("proof.txt"))?;
    let spec_defs = load_cluster_spec_defs(work, tool, core_list, &properties_order)?;
    let spec_has_node_eqb = spec_defs.get("Node_eqb").is_some();
    let (exec_defs, decided_properties, explored_properties, has_still_x, exec_eqb_ok_types) =
        load_cluster_exec_defs(work, tool, core_spec, &spec_defs, &properties_order)?;

    Ok(Some(PrintedCluster {
        spec_defs,
        exec_defs,
        properties_order,
        decided_properties,
        explored_properties,
        has_still_x,
        spec_has_node_eqb,
        exec_eqb_ok_types,
    }))
}

fn load_cluster_spec_defs(
    work: &WorkDir,
    tool: &RocqTool,
    core_list: &CoreList,
    properties_order: &[String],
) -> Result<PrintedSpec, RustGenError> {
    let mut spec_roots: Vec<String> = [
        "State", "Init", "Take", "Next", "to_of", "NodeEq", "Node_eqb",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for p in properties_order
        .iter()
        .chain(core_list.cluster().covered().iter())
    {
        if !spec_roots.iter().any(|existing| existing == p) {
            spec_roots.push(p.clone());
        }
    }
    let spec_refs: Vec<&str> = spec_roots.iter().map(String::as_str).collect();
    load_module_reachable(work, tool, "Proof.Spec", &spec_refs, true, &BTreeSet::new())
}

type LoadedExec = (
    PrintedSpec,
    Vec<String>,
    BTreeSet<String>,
    bool,
    BTreeSet<String>,
);

fn collect_exec_candidates(
    core_spec: &PrintedSpec,
    spec_defs: &PrintedSpec,
    properties_order: &[String],
) -> (Vec<String>, Vec<(String, String)>) {
    let mut exec_candidates: Vec<String> = [
        "StateX",
        "den",
        "initX",
        "takeX",
        "nextX",
        "StateXOK",
        "Node_eqb",
        "Message_eqb",
        "stillX",
        "stillX_ok",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for p in properties_order {
        exec_candidates.push(format!("{p}X"));
        exec_candidates.push(format!("{p}_explored"));
    }
    let mut ok_probe_names = Vec::new();
    let mut probed_types: BTreeSet<&str> = BTreeSet::new();
    for (name, def) in core_spec.iter().chain(spec_defs.iter()) {
        if matches!(def, PrintedDef::Record(_) | PrintedDef::Inductive(_))
            && probed_types.insert(name)
        {
            let lemma = format!("{name}_eqb_ok");
            exec_candidates.push(lemma.clone());
            ok_probe_names.push((name.to_owned(), lemma));
        }
    }
    (exec_candidates, ok_probe_names)
}

fn load_cluster_exec_defs(
    work: &WorkDir,
    tool: &RocqTool,
    core_spec: &PrintedSpec,
    spec_defs: &PrintedSpec,
    properties_order: &[String],
) -> Result<LoadedExec, RustGenError> {
    let (exec_candidates, ok_probe_names) =
        collect_exec_candidates(core_spec, spec_defs, properties_order);
    let exec_refs: Vec<&str> = exec_candidates.iter().map(String::as_str).collect();
    let located_exec: BTreeSet<String> = locate_names_in(work, tool, "Proof.Exec", &exec_refs)?
        .into_iter()
        .collect();
    let decided_properties: Vec<String> = properties_order
        .iter()
        .filter(|p| located_exec.contains(&format!("{p}X")))
        .cloned()
        .collect();
    let explored_properties: BTreeSet<String> = properties_order
        .iter()
        .filter(|p| located_exec.contains(&format!("{p}_explored")))
        .cloned()
        .collect();
    let has_still_x = located_exec.contains("stillX") && located_exec.contains("stillX_ok");
    let exec_eqb_ok_types: BTreeSet<String> = ok_probe_names
        .into_iter()
        .filter_map(|(ty, lemma)| located_exec.contains(&lemma).then_some(ty))
        .collect();
    let mut print_roots: Vec<String> = [
        "StateX",
        "den",
        "initX",
        "takeX",
        "nextX",
        "StateXOK",
        "Node_eqb",
        "Message_eqb",
    ]
    .into_iter()
    .filter(|n| located_exec.contains(*n))
    .map(str::to_owned)
    .collect();
    if has_still_x {
        print_roots.push("stillX".to_owned());
    }
    for p in &decided_properties {
        print_roots.push(format!("{p}X"));
    }
    let print_refs: Vec<&str> = print_roots.iter().map(String::as_str).collect();
    let skip_exec: BTreeSet<String> = located_exec
        .iter()
        .filter(|n| n.ends_with("_ok") || n.ends_with("_explored"))
        .cloned()
        .collect();
    let exec_defs =
        load_module_reachable(work, tool, "Proof.Exec", &print_refs, false, &skip_exec)?;
    Ok((
        exec_defs,
        decided_properties,
        explored_properties,
        has_still_x,
        exec_eqb_ok_types,
    ))
}

fn locate_exec(rocq_folder: &Path) -> Result<PathBuf, RustGenError> {
    let direct = rocq_folder.join("Exec.v");
    if direct.is_file() {
        return Ok(direct);
    }
    let generated = rocq_folder.join("out").join("Exec.v");
    if generated.is_file() {
        return Ok(generated);
    }
    Err(RustGenError::at(
        rocq_folder.display().to_string(),
        "no `Exec.v` or `out/Exec.v` found for cluster specification",
    ))
}

fn read_proof_properties(path: &Path) -> Result<Vec<String>, RustGenError> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|error| RustGenError::at(path.display().to_string(), error.to_string()))?;
    let mut props = Vec::new();
    for line in text.lines() {
        let code = line.split('#').next().unwrap_or("").trim();
        if let Some(rest) = code.strip_prefix("property") {
            let trimmed = rest.trim();
            if !trimmed.is_empty() && rest.starts_with(char::is_whitespace) {
                let name = trimmed.split_whitespace().next().unwrap_or("");
                if !name.is_empty() && !props.iter().any(|p| p == name) {
                    props.push(name.to_owned());
                }
            }
        }
    }
    Ok(props)
}
