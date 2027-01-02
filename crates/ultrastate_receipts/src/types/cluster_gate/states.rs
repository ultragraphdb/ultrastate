// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Exploration state-comparison verification pipeline for `ClusterGate` (`gate --states`).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::covering::{compile_spec_exec_and_print, label_of};
use super::fixture::ClusterInput;
use super::printed_cluster::PrintedClusterInfo;
use super::probe;
use super::runner::{
    build_cluster_libraries, compile_dag, run_probe_batch, stage_and_run_explorer, ClusterWorkspace,
};
use super::states_meta::{verify_states_dir, StatesMeta};
use super::{emit, emit_outcomes, ClusterGate, ClusterProved};
use crate::types::rocq_gate::{BuildFolder, Outcome, RocqTool};
use crate::utils::paths::join;
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::read_text;
use crate::{
    ClusterReceipt, PropertyStatus, ReceiptError, RocqProof, Runner, SearchMode, StillMode,
};

pub(super) struct StatesOutcome {
    pub(super) proved: ClusterProved,
    pub(super) meta: Option<StatesMeta>,
    pub(super) info: Option<PrintedClusterInfo>,
    pub(super) proof_props: Vec<String>,
}

impl StatesOutcome {
    fn failed(claim: &str, outcome: Outcome) -> Self {
        Self {
            proved: ClusterProved::single(claim, outcome),
            meta: None,
            info: None,
            proof_props: Vec::new(),
        }
    }
}

pub(super) fn run_states(
    gate: &ClusterGate,
    folder: &Path,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    let _lock = BuildFolder::lock(&gate.build)?;
    let tool = RocqTool::find(&gate.rocq, &rocq_pin(&gate.root)?)?;
    Ok(run_states_locked(gate, folder, &tool, out)?.proved)
}

pub(super) fn run_states_locked(
    gate: &ClusterGate,
    folder: &Path,
    tool: &RocqTool,
    out: &mut impl Write,
) -> Result<StatesOutcome, ReceiptError> {
    let input = ClusterInput::load(
        &gate.root,
        folder,
        gate.library.as_deref(),
        gate.files.as_deref(),
        false,
    )?;
    let label = label_of(folder, &gate.root);
    let receipt = ClusterReceipt::new(folder, &gate.root, gate.library.as_deref());
    let ws = ClusterWorkspace::new(&gate.build, &format!("states/{label}"));
    ws.clear_all()?;
    let runner = Runner::new(gate.jobs, gate.caps);

    let states_dir = match obtain_states_dir(gate, &input, &receipt, &ws, &label, runner, out)? {
        Ok(dir) => dir,
        Err(fail) => return Ok(StatesOutcome::failed("explorer", fail)),
    };
    let meta = match verify_states_dir(&states_dir) {
        Ok(m) => m,
        Err(why) => {
            let outcome = Outcome::Refused(why);
            emit(out, &format!("{label}: states: {outcome}\n"))?;
            return Ok(StatesOutcome::failed("states", outcome));
        }
    };
    let info = build_and_print_cluster(&ws, tool, &receipt, &input, runner)?;
    let outcomes = compile_and_probe_states(
        &ws,
        tool,
        &gate.root,
        &input,
        &info,
        &states_dir,
        &meta,
        gate.only_claim.as_deref(),
        runner,
    )?;
    emit_outcomes(out, &label, &outcomes)?;
    let properties = classify_properties(&input, &info);
    let proved = assemble_states_proved(outcomes, &meta, properties);
    let proof_props = input
        .proof_list()
        .map_or_else(Vec::new, |pl| pl.properties().to_vec());
    Ok(StatesOutcome {
        proved,
        meta: Some(meta),
        info: Some(info),
        proof_props,
    })
}

fn build_and_print_cluster(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    receipt: &ClusterReceipt,
    input: &ClusterInput,
    runner: Runner,
) -> Result<PrintedClusterInfo, ReceiptError> {
    build_cluster_libraries(
        ws,
        tool,
        &receipt.library(),
        &receipt.step_library(),
        &receipt.cluster_library(),
        runner,
    )?;
    let info = compile_spec_exec_and_print(ws, tool, input, runner)?;
    if !info.has_state_x_ok() {
        return Err(ReceiptError::invalid("Proof.Exec is missing `StateXOK`"));
    }
    Ok(info)
}

fn obtain_states_dir(
    gate: &ClusterGate,
    input: &ClusterInput,
    receipt: &ClusterReceipt,
    ws: &ClusterWorkspace,
    label: &str,
    runner: Runner,
    out: &mut impl Write,
) -> Result<Result<PathBuf, Outcome>, ReceiptError> {
    if !input.prewritten_states().is_empty() {
        ws.clear_sub("states_work")?;
        let dir = ws.states_work_dir();
        for (name, bytes) in input.prewritten_states() {
            let dst = dir.join(name);
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent).map_err(|e| ReceiptError::io(parent, &e))?;
            }
            std::fs::write(&dst, bytes).map_err(|e| ReceiptError::io(&dst, &e))?;
        }
        return Ok(Ok(dir));
    }
    let text_v = input.text_v_path().ok_or_else(|| {
        ReceiptError::invalid("gate --states requires `states/Text.v` in --files DIR")
    })?;
    let crate_folder = input.crate_folder().ok_or_else(|| {
        ReceiptError::invalid("gate --states requires a crate folder or fixture states/")
    })?;
    if let Some(fail) = stage_and_run_explorer(
        ws,
        &gate.build,
        &gate.root,
        &receipt.library(),
        crate_folder,
        input.config().crate_name(),
        text_v,
        &gate.cargo,
        gate.explorer.as_ref(),
        runner,
    )? {
        emit(out, &format!("{label}: explorer: {fail}\n"))?;
        return Ok(Err(fail));
    }
    Ok(Ok(ws.states_work_dir()))
}

#[expect(
    clippy::too_many_arguments,
    reason = "stages state files, compiles DAG, and runs gate-owned state probes"
)]
fn compile_and_probe_states(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    root: &Path,
    input: &ClusterInput,
    info: &PrintedClusterInfo,
    states_dir: &Path,
    meta: &StatesMeta,
    only_claim: Option<&str>,
    runner: Runner,
) -> Result<BTreeMap<String, Outcome>, ReceiptError> {
    let failed = stage_and_compile_state_files(ws, tool, states_dir, meta, runner)?;
    let axioms = read_text(&join(root, RocqProof::AXIOMS))?;
    let specs = build_state_probe_specs(ws, input, info, meta);
    let mut outcomes = BTreeMap::new();
    let mut ready = Vec::new();
    for (claim, text, needs) in specs {
        if only_claim.is_some_and(|only| only != claim) {
            continue;
        }
        if let Some((bad, why)) = needs
            .iter()
            .find_map(|u| failed.get(u).map(|w| (u.as_str(), w)))
        {
            let _o = outcomes.insert(
                claim,
                Outcome::Refused(format!("{bad} failed to compile: {why}")),
            );
            continue;
        }
        ready.push((claim, text));
    }
    if !ready.is_empty() {
        let batch = run_probe_batch(ws, tool, &ready, &axioms, runner)?;
        outcomes.extend(batch);
    }
    Ok(outcomes)
}

fn stage_and_compile_state_files(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    states_dir: &Path,
    meta: &StatesMeta,
    runner: Runner,
) -> Result<BTreeMap<String, String>, ReceiptError> {
    let mut units = Vec::new();
    let mut texts = BTreeMap::new();
    let mut names = vec!["Text.v".to_owned(), "Start.v".to_owned()];
    for (idx, _, _) in &meta.file_counts {
        names.push(format!("States_{idx}.v"));
    }
    for name in &names {
        let src = states_dir.join(name);
        let bytes = std::fs::read(&src).map_err(|e| ReceiptError::io(&src, &e))?;
        let rel = ws.rel_file(name);
        ws.write(&rel, &bytes)?;
        let _t = texts.insert(rel.clone(), bytes);
        units.push(rel);
    }
    compile_dag(ws, tool, &units, &texts, false, runner)
}

fn build_state_probe_specs(
    ws: &ClusterWorkspace,
    input: &ClusterInput,
    info: &PrintedClusterInfo,
    meta: &StatesMeta,
) -> Vec<(String, String, Vec<String>)> {
    let instance = input.config().instance();
    let decided_props: Vec<String> = input
        .proof_list()
        .map_or(&[][..], |pl| pl.properties())
        .iter()
        .filter(|p| info.has_exec_prop(p))
        .cloned()
        .collect();
    let still_computed = input.config().still_mode() == Some(&StillMode::Computed);
    let mut specs = vec![
        (
            "Text".to_owned(),
            probe::probe_text(info, instance, &decided_props, still_computed),
            vec![ws.rel_file("Text.v")],
        ),
        (
            "Start".to_owned(),
            probe::probe_start(instance),
            vec![ws.rel_file("Text.v"), ws.rel_file("Start.v")],
        ),
    ];
    for (idx, n, sp) in &meta.file_counts {
        specs.push((
            format!("States_{idx}"),
            probe::probe_states_file(instance, *idx, *n, *sp),
            vec![
                ws.rel_file("Text.v"),
                ws.rel_file(&format!("States_{idx}.v")),
            ],
        ));
    }
    specs
}

pub(super) fn classify_properties(
    input: &ClusterInput,
    info: &PrintedClusterInfo,
) -> Vec<(String, PropertyStatus)> {
    let Some(proof_list) = input.proof_list() else {
        return Vec::new();
    };
    let search = input.config().search_mode();
    let mut out = Vec::with_capacity(proof_list.properties().len());
    for prop in proof_list.properties() {
        let status = if !info.has_exec_prop(prop) {
            PropertyStatus::NotExplored
        } else {
            match search {
                Some(SearchMode::Covering) => {
                    if input.config().covered().iter().any(|c| c == prop) {
                        PropertyStatus::CoveredBy(format!("{prop}_covered"))
                    } else {
                        PropertyStatus::NotCovered
                    }
                }
                Some(SearchMode::Full) | None => PropertyStatus::Explored,
            }
        };
        out.push((prop.clone(), status));
    }
    out
}

fn assemble_states_proved(
    outcomes: BTreeMap<String, Outcome>,
    meta: &StatesMeta,
    properties: Vec<(String, PropertyStatus)>,
) -> ClusterProved {
    let mut proved = ClusterProved::with_outcomes(outcomes);
    proved.states_kept = meta.states;
    proved.state_files = meta.files;
    proved.successors = meta.steps;
    proved.sweep = meta.sweep_line.clone();
    proved.conditions = meta.conditions.clone();
    proved.properties = properties;
    proved
}
