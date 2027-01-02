// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Full cluster verification and `rocq/cluster.receipt.md` sealing (`gate --cluster`).

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use super::covering::{label_of, report_skip, run_covering_locked};
use super::states::{run_states_locked, StatesOutcome};
use super::states_meta::crosscheck_states_meta;
use super::{emit, ClusterGate, ClusterProved};
use crate::types::rocq_gate::{BuildFolder, Outcome, RocqTool};
use crate::utils::pins::rocq_pin;
use crate::{ClusterReceipt, ClusterResult, CoreReceipt, ReceiptError, SearchMode, Status};

pub(super) fn run_cluster(
    gate: &ClusterGate,
    folder: &Path,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    if gate.explorer.is_some() {
        return Err(ReceiptError::invalid(
            "gate --cluster does not take --explorer",
        ));
    }
    gate.check_list()?;
    let receipt = ClusterReceipt::new(folder, &gate.root, gate.library.as_deref());
    let label = label_of(folder, &gate.root);
    if receipt.compare()?.status() == Status::Current {
        report_skip(out, &label)?;
        return Ok(ClusterProved::skipped());
    }
    let core_status = receipt.core_receipt().compare()?.status();
    if core_status != Status::Current {
        return Err(ReceiptError::invalid(format!(
            "sibling `{}` is {core_status}",
            CoreReceipt::RECORD
        )));
    }
    let before = receipt.snapshot()?;
    let search_mode = before
        .config()
        .search_mode()
        .ok_or_else(|| ReceiptError::invalid("core.txt does not declare a cluster"))?;
    let _lock = BuildFolder::lock(&gate.build)?;
    let tool = RocqTool::find(&gate.rocq, &rocq_pin(&gate.root)?)?;
    run_cluster_steps(
        gate,
        folder,
        &receipt,
        &before,
        search_mode,
        &tool,
        &label,
        out,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "runs covering, states, crosschecks, and seals cluster receipt under lock"
)]
fn run_cluster_steps(
    gate: &ClusterGate,
    folder: &Path,
    receipt: &ClusterReceipt,
    before: &crate::ClusterSnapshot,
    search_mode: SearchMode,
    tool: &RocqTool,
    label: &str,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    let mut all_outcomes = BTreeMap::new();
    let covering_outcomes = if search_mode == SearchMode::Covering {
        let cov = run_covering_locked(gate, folder, tool, out)?;
        let map = cov.outcomes().clone();
        all_outcomes.extend(map.clone());
        if !cov.is_proved() {
            return Ok(ClusterProved::with_outcomes(all_outcomes));
        }
        map
    } else {
        BTreeMap::new()
    };
    let states_res = run_states_locked(gate, folder, tool, out)?;
    all_outcomes.extend(states_res.proved.outcomes().clone());
    if !states_res.proved.is_proved() {
        return Ok(ClusterProved::with_outcomes(all_outcomes));
    }
    if let Err(why) = validate_cluster_results(before, search_mode, &covering_outcomes, &states_res)
    {
        let outcome = Outcome::Refused(why);
        emit(out, &format!("{label}: crosscheck: {outcome}\n"))?;
        let _x = all_outcomes.insert("crosscheck".to_owned(), outcome);
        return Ok(ClusterProved::with_outcomes(all_outcomes));
    }
    let Some(meta) = states_res.meta else {
        return Ok(ClusterProved::with_outcomes(all_outcomes));
    };
    if gate.only_claim.is_some() {
        let mut proved = states_res.proved;
        proved.outcomes = all_outcomes;
        return Ok(proved);
    }
    seal_verified(
        receipt,
        before,
        search_mode,
        meta,
        states_res.proved,
        all_outcomes,
        label,
        out,
    )
}

fn validate_cluster_results(
    before: &crate::ClusterSnapshot,
    search_mode: SearchMode,
    covering_outcomes: &BTreeMap<String, Outcome>,
    states_res: &StatesOutcome,
) -> Result<(), String> {
    let Some(meta) = &states_res.meta else {
        return Err("states metadata missing".to_owned());
    };
    crosscheck_states_meta(meta, before.config(), covering_outcomes)?;
    if search_mode == SearchMode::Covering {
        let Some(info) = &states_res.info else {
            return Err("printed cluster info missing".to_owned());
        };
        for prop in before.config().covered() {
            if !states_res.proof_props.iter().any(|p| p == prop) {
                return Err(format!(
                    "core.txt declares `covered {prop}`, but `proof.txt` does not list `{prop}`"
                ));
            }
            if !info.has_exec_prop(prop) {
                return Err(format!(
                    "core.txt declares `covered {prop}`, but `Exec.v` is missing `{prop}X`"
                ));
            }
            if !info.has_exec_explored(prop) {
                return Err(format!(
                    "core.txt declares `covered {prop}`, but `Exec.v` is missing `{prop}_explored`"
                ));
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "re-snapshots inputs, checks sibling currency, and seals rocq/cluster.receipt.md"
)]
fn seal_verified(
    receipt: &ClusterReceipt,
    before: &crate::ClusterSnapshot,
    search_mode: SearchMode,
    meta: super::states_meta::StatesMeta,
    mut proved: ClusterProved,
    all_outcomes: BTreeMap<String, Outcome>,
    label: &str,
    out: &mut impl Write,
) -> Result<ClusterProved, ReceiptError> {
    let after = receipt.snapshot()?;
    if after != *before {
        return Err(ReceiptError::invalid(
            "cluster inputs changed during verification; receipt not written",
        ));
    }
    let core_after = receipt.core_receipt().compare()?.status();
    if core_after != Status::Current {
        return Err(ReceiptError::invalid(format!(
            "sibling `{}` became {core_after} during verification; receipt not written",
            CoreReceipt::RECORD
        )));
    }
    let result = ClusterResult::new(
        search_mode,
        meta.states,
        meta.files,
        meta.steps,
        meta.sweep_line,
        meta.conditions,
        proved.properties().to_vec(),
    );
    receipt.write_snapshot(before, &result)?;
    emit(
        out,
        &format!(
            "{label}: sealed ({} states, {} files, {} successors)\n",
            meta.states, meta.files, meta.steps
        ),
    )?;
    proved.outcomes = all_outcomes;
    Ok(proved)
}
