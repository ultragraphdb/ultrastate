// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Covering-search verification pipeline for `ClusterGate` (`gate --covering`).

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;

use super::fixture::ClusterInput;
use super::printed_cluster::{cluster_print_probe, PrintedClusterInfo};
use super::probe;
use super::runner::{
    build_cluster_libraries, compile_dag, run_probe, run_probe_batch, run_single_rocq,
    ClusterWorkspace,
};
use super::{emit, emit_outcomes, ClusterGate, ClusterProved};
use crate::types::rocq_gate::{BuildFolder, Outcome, RocqTool};
use crate::utils::paths::{join, shown};
use crate::utils::pins::rocq_pin;
use crate::utils::text_files::read_text;
use crate::{ClusterReceipt, ReceiptError, RocqProof, Runner, SearchMode, StillMode};

pub(super) fn run_covering(
    gate: &ClusterGate,
    folder: &Path,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    let _lock = BuildFolder::lock(&gate.build)?;
    let tool = RocqTool::find(&gate.rocq, &rocq_pin(&gate.root)?)?;
    run_covering_locked(gate, folder, &tool, out)
}

pub(super) fn run_covering_locked(
    gate: &ClusterGate,
    folder: &Path,
    tool: &RocqTool,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    let input = ClusterInput::load(
        &gate.root,
        folder,
        gate.library.as_deref(),
        gate.files.as_deref(),
        true,
    )?;
    if input.config().search_mode() != Some(SearchMode::Covering) {
        return Err(ReceiptError::invalid(
            "gate --covering requires `search covering` in core.txt",
        ));
    }
    let label = label_of(folder, &gate.root);
    let receipt = ClusterReceipt::new(folder, &gate.root, gate.library.as_deref());
    let ws = ClusterWorkspace::new(&gate.build, &format!("covering/{label}"));
    ws.clear_all()?;
    let runner = Runner::new(gate.jobs, gate.caps);
    build_cluster_libraries(
        &ws,
        tool,
        &receipt.library(),
        &receipt.step_library(),
        &receipt.cluster_library(),
        runner,
    )?;
    let info = compile_spec_exec_and_print(&ws, tool, &input, runner)?;
    if !info.has_state_x_ok() {
        return Err(ReceiptError::invalid("Proof.Exec is missing `StateXOK`"));
    }
    if info.histories().is_empty() {
        return Err(ReceiptError::invalid(
            "gate --covering requires at least one history field on Proof.Spec.State",
        ));
    }
    let mut outcomes = BTreeMap::new();
    let skip_still = still_refusal_reason(
        input.config().still_mode(),
        input.config().search_mode(),
        info.has_still_x(),
    );
    if let Some(reason) = &skip_still {
        if gate.only_claim.as_deref().is_none_or(|c| c == "Still") {
            let _s = outcomes.insert("Still".to_owned(), Outcome::Refused(reason.clone()));
        }
    }
    let failed_units = stage_and_compile_covering(&ws, tool, &input, skip_still.is_some(), runner)?;
    let axioms = read_text(&join(&gate.root, RocqProof::AXIOMS))?;
    evaluate_covering_probes(
        &ws,
        tool,
        &input,
        &info,
        &failed_units,
        skip_still.is_none(),
        gate.only_claim.as_deref(),
        &axioms,
        runner,
        &mut outcomes,
    )?;
    emit_outcomes(out, &label, &outcomes)?;
    Ok(ClusterProved::with_outcomes(outcomes))
}

pub(super) fn compile_spec_exec_and_print(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    input: &ClusterInput,
    runner: Runner,
) -> Result<PrintedClusterInfo, ReceiptError> {
    let spec_bytes =
        std::fs::read(input.spec_path()).map_err(|e| ReceiptError::io(input.spec_path(), &e))?;
    let exec_bytes =
        std::fs::read(input.exec_path()).map_err(|e| ReceiptError::io(input.exec_path(), &e))?;
    let spec_rel = ws.rel_file("Spec.v");
    let exec_rel = ws.rel_file("Exec.v");
    ws.write(&spec_rel, &spec_bytes)?;
    ws.write(&exec_rel, &exec_bytes)?;
    let _s = run_single_rocq(ws, tool, &spec_rel, "Proof.Spec", runner)?;
    let _e = run_single_rocq(ws, tool, &exec_rel, "Proof.Exec", runner)?;
    let print_rel = ws.rel_probe("print_cluster");
    ws.write(&print_rel, cluster_print_probe().as_bytes())?;
    let printed = run_single_rocq(ws, tool, &print_rel, "print_cluster", runner)?;
    PrintedClusterInfo::parse(&printed).map_err(ReceiptError::invalid)
}

fn still_refusal_reason(
    still_mode: Option<&StillMode>,
    search: Option<SearchMode>,
    has_still_x: bool,
) -> Option<String> {
    match (search, still_mode) {
        (Some(SearchMode::Covering), Some(StillMode::Proved)) => None,
        (Some(SearchMode::Covering), Some(StillMode::Computed)) if has_still_x => None,
        (Some(SearchMode::Covering), Some(StillMode::Computed)) => Some(
            "`still computed` requires `Proof.Exec.stillX`, which is missing".to_owned(),
        ),
        (Some(SearchMode::Covering), Some(StillMode::Invariant(name))) => Some(format!(
            "`still invariant {name}` is refused: covering search does not establish reachability of kept states"
        )),
        (Some(SearchMode::Covering), None) => Some(
            "missing `still` line in core.txt: Next_covers is false unless covering states are Still"
                .to_owned(),
        ),
        _ => None,
    }
}

fn stage_and_compile_covering(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    input: &ClusterInput,
    skip_still: bool,
    runner: Runner,
) -> Result<BTreeMap<String, String>, ReceiptError> {
    let mut texts = BTreeMap::new();
    let mut units = Vec::new();
    let mut files = input.covering_files().clone();
    let mut ordered: Vec<String> = input.covering_order().to_vec();
    let mut seen: BTreeSet<String> = ordered.iter().cloned().collect();
    for (name, bytes) in input.hand_files() {
        let _h = files.insert(name.clone(), bytes.clone());
        if seen.insert(name.clone()) {
            ordered.push(name.clone());
        }
    }
    for name in &ordered {
        if skip_still && name == "Still.v" {
            continue;
        }
        let Some(bytes) = files.get(name) else {
            continue;
        };
        let rel = ws.rel_file(name);
        ws.write(&rel, bytes)?;
        let _t = texts.insert(rel.clone(), bytes.clone());
        units.push(rel);
    }
    compile_dag(ws, tool, &units, &texts, false, runner)
}

#[expect(
    clippy::too_many_arguments,
    reason = "evaluates Covers gate probe first then dispatches remaining covering claims"
)]
fn evaluate_covering_probes(
    ws: &ClusterWorkspace,
    tool: &RocqTool,
    input: &ClusterInput,
    info: &PrintedClusterInfo,
    failed_units: &BTreeMap<String, String>,
    check_still: bool,
    only_claim: Option<&str>,
    axioms_text: &str,
    runner: Runner,
    outcomes: &mut BTreeMap<String, Outcome>,
) -> Result<(), ReceiptError> {
    let covers_outcome = match unit_failure(ws, failed_units, &["Covers.v"]) {
        Some(why) => Outcome::Refused(why),
        None => run_probe(
            ws,
            tool,
            "Covers",
            &probe::probe_covers(info),
            axioms_text,
            runner,
        )?,
    };
    let covers_ok = covers_outcome.holds();
    let _c = outcomes.insert("Covers".to_owned(), covers_outcome);
    if only_claim == Some("Covers") {
        return Ok(());
    }

    let specs = build_covering_probe_specs(input, info, check_still);
    let mut ready = Vec::new();
    for (claim, text, mut needs) in specs {
        if only_claim.is_some_and(|only| only != claim) {
            continue;
        }
        let owned_cov;
        if let Some(prop) = claim.strip_suffix("_covered") {
            owned_cov = format!("Covered_{prop}.v");
            needs[1] = &owned_cov;
        }
        if !covers_ok {
            let _o = outcomes.insert(claim, Outcome::NotTried("Covers was not proved".to_owned()));
            continue;
        }
        if let Some(why) = unit_failure(ws, failed_units, &needs) {
            let _o = outcomes.insert(claim, Outcome::Refused(why));
            continue;
        }
        ready.push((claim, text));
    }
    if !ready.is_empty() {
        let results = run_probe_batch(ws, tool, &ready, axioms_text, runner)?;
        outcomes.extend(results);
    }
    Ok(())
}

fn build_covering_probe_specs(
    input: &ClusterInput,
    info: &PrintedClusterInfo,
    check_still: bool,
) -> Vec<(String, String, Vec<&'static str>)> {
    let mut specs = vec![
        (
            "Covers_refl".to_owned(),
            probe::probe_covers_refl(info),
            vec!["Covers.v", "Order.v"],
        ),
        (
            "Covers_trans".to_owned(),
            probe::probe_covers_trans(info),
            vec!["Covers.v", "Order.v"],
        ),
        (
            "Next_covers".to_owned(),
            probe::probe_next_covers(info),
            vec!["Covers.v", "Next.v"],
        ),
    ];
    if check_still {
        let still_probe = match input.config().still_mode() {
            Some(StillMode::Computed) => probe::probe_still_computed(info),
            _ => probe::probe_still_proved(info),
        };
        specs.push((
            "Still".to_owned(),
            still_probe,
            vec!["Covers.v", "Next.v", "Still.v"],
        ));
    }
    for prop in input.config().covered() {
        specs.push((
            format!("{prop}_covered"),
            probe::probe_covered(info, prop),
            vec!["Covers.v", ""],
        ));
    }
    specs
}

fn unit_failure(
    ws: &ClusterWorkspace,
    failed_units: &BTreeMap<String, String>,
    needs: &[&str],
) -> Option<String> {
    for &unit in needs {
        if unit.is_empty() {
            continue;
        }
        let rel = ws.rel_file(unit);
        if let Some(why) = failed_units.get(&rel) {
            return Some(format!("{unit} failed to compile: {why}"));
        }
    }
    None
}

pub(super) fn label_of(folder: &Path, root: &Path) -> String {
    let label = shown(folder, root);
    if label.is_empty() {
        ".".to_owned()
    } else {
        label
    }
}

pub(super) fn report_skip(out: &mut impl Write, label: &str) -> Result<(), ReceiptError> {
    emit(out, &format!("{label}: current\n"))
}
