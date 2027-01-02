// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Probe scheduling and axiom evaluation for `CoreGate`.

mod build;
mod dag;

use std::collections::{BTreeMap, BTreeSet};

use super::plan::{CorePlan, FieldBounds};
use super::printed_core::PrintedCoreSpec;
use super::probe;
use crate::types::rocq_gate::{listed_axioms, Outcome, RocqTool, Verdict};
use crate::{Caps, ReceiptError, Runner};

pub(crate) use build::{build_and_run_check, CoreWorkspace};
pub(crate) use dag::{build_libraries, compile_and_print_spec};

struct StagedUnits {
    units: Vec<String>,
    texts: BTreeMap<String, Vec<u8>>,
}

/// A scheduled probe claim to run after its `Proof` dependencies compile.
struct ProbeSpec {
    claim: String,
    file: String,
    needs_units: Vec<String>,
    counts_cases: bool,
    lemma_weight: u64,
}

/// Builds probe specifications, compiles all `Proof` units, runs all probes, and returns
/// `(outcomes, total_cases, total_lemmas)`.
#[expect(
    clippy::too_many_arguments,
    reason = "orchestrates proof DAG compilation and probe evaluation from gathered core inputs"
)]
pub(crate) fn compile_and_probe_core(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    spec: &PrintedCoreSpec,
    plan: &CorePlan,
    emitted_cases: &[String],
    instance: &str,
    axioms_text: &str,
    only_claim: Option<&str>,
    runner: Runner,
) -> Result<(BTreeMap<String, Outcome>, u64, u64), ReceiptError> {
    let staged = stage_units(ws, plan, emitted_cases)?;
    let mut probes = build_probes(ws, spec, plan, plan.domain_bounds(), instance)?;
    let only_roots = only_claim.map(|target| {
        probes.retain(|p| p.claim == target);
        probes
            .iter()
            .flat_map(|p| p.needs_units.iter().cloned())
            .collect::<BTreeSet<String>>()
    });
    let failed_units = dag::compile_dag(
        ws,
        tool,
        &staged.units,
        &staged.texts,
        false,
        only_roots.as_ref(),
        runner,
    )?;
    let listed = listed_axioms(axioms_text);
    let mut outcomes = BTreeMap::new();
    let mut ready = Vec::new();
    let mut meta = BTreeMap::new();
    let mut total_lemmas = 0_u64;

    for p in probes {
        total_lemmas += p.lemma_weight;
        if let Some((bad, why)) = p
            .needs_units
            .iter()
            .find_map(|u| failed_units.get(u).map(|w| (u, w)))
        {
            let _o = outcomes.insert(
                p.claim,
                Outcome::Refused(format!("{bad} failed to compile: {why}")),
            );
            continue;
        }
        let job = tool.compile_with(ws.root(), ws.options(), &p.file);
        ready.push((p.claim.clone(), job));
        let _m = meta.insert(p.claim, p.counts_cases);
    }

    let mut total_cases = 0_u64;
    runner.run(ready, |claim, report| {
        let text = String::from_utf8_lossy(report.output());
        let outcome = if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output(&claim, report.output())?;
            fail
        } else {
            interpret_verdict(
                Verdict::read(&text, &listed),
                meta.get(&claim).copied().unwrap_or(false),
                &mut total_cases,
                ws,
                &claim,
                report.output(),
            )?
        };
        let _o = outcomes.insert(claim, outcome);
        Ok(Vec::new())
    })?;
    Ok((outcomes, total_cases, total_lemmas))
}

fn stage_units(
    ws: &CoreWorkspace,
    plan: &CorePlan,
    emitted_cases: &[String],
) -> Result<StagedUnits, ReceiptError> {
    let mut texts = BTreeMap::new();
    let mut units = Vec::new();
    for (name, bytes) in plan.files() {
        let rel = ws.rel_file(name);
        ws.write(&rel, bytes)?;
        let _t = texts.insert(rel.clone(), bytes.clone());
        units.push(rel);
    }
    for name in emitted_cases {
        let rel = ws.rel_file(name);
        let path = ws.files_dir().join(name);
        let bytes = std::fs::read(&path).map_err(|error| ReceiptError::io(&path, &error))?;
        let _t = texts.insert(rel.clone(), bytes);
        units.push(rel);
    }
    units.sort();
    Ok(StagedUnits { units, texts })
}

fn interpret_verdict(
    verdict: Verdict,
    counts_cases: bool,
    total_cases: &mut u64,
    ws: &CoreWorkspace,
    claim: &str,
    output: &[u8],
) -> Result<Outcome, ReceiptError> {
    match verdict {
        Verdict::Closed(count) if counts_cases => match count {
            Some(n) => {
                *total_cases += n;
                Ok(Outcome::Proved)
            }
            None => Ok(Outcome::Refused("probe printed no case count".to_owned())),
        },
        Verdict::Closed(_) => Ok(Outcome::Proved),
        Verdict::Open(axioms) => Ok(Outcome::Open(axioms)),
        Verdict::Unreadable => {
            ws.keep_output(claim, output)?;
            Ok(Outcome::Refused(
                "probe output could not be read".to_owned(),
            ))
        }
    }
}

fn push_probe(
    ws: &CoreWorkspace,
    probes: &mut Vec<ProbeSpec>,
    claim: &str,
    text: &str,
    needs: &[&str],
    counts_cases: bool,
    lemma_weight: u64,
) -> Result<(), ReceiptError> {
    let rel = ws.rel_probe(claim);
    ws.write(&rel, text.as_bytes())?;
    probes.push(ProbeSpec {
        claim: claim.to_owned(),
        file: rel,
        needs_units: needs.iter().map(|n| ws.rel_file(n)).collect(),
        counts_cases,
        lemma_weight,
    });
    Ok(())
}

fn build_probes(
    ws: &CoreWorkspace,
    spec: &PrintedCoreSpec,
    plan: &CorePlan,
    domain_bounds: &BTreeMap<String, FieldBounds>,
    instance: &str,
) -> Result<Vec<ProbeSpec>, ReceiptError> {
    let mut p = Vec::new();
    let dr_n = u64::try_from(plan.domain_read_lemmas().len()).unwrap_or(u64::MAX);
    let si_n = u64::try_from(plan.step_index_lemmas().len()).unwrap_or(u64::MAX);
    push_probe(
        ws,
        &mut p,
        "Names",
        &probe::probe_names(spec, domain_bounds, instance),
        &["Names.v"],
        false,
        1,
    )?;
    push_probe(
        ws,
        &mut p,
        "Step_closed",
        &probe::probe_step_closed(spec, instance),
        &["Names.v", "Step_closed.v"],
        false,
        1,
    )?;
    push_probe(
        ws,
        &mut p,
        "Domain_read",
        &probe::probe_generated_lemmas("Domain_read", plan.domain_read_lemmas(), instance),
        &["Names.v", "Domain_read.v"],
        false,
        dr_n,
    )?;
    push_probe(
        ws,
        &mut p,
        "Step_index",
        &probe::probe_generated_lemmas("Step_index", plan.step_index_lemmas(), instance),
        &["Names.v", "Step_index.v"],
        false,
        si_n,
    )?;
    push_probe(ws, &mut p, "Lib", &probe::probe_lib(), &["Lib.v"], true, 1)?;
    push_probe(
        ws,
        &mut p,
        "Init",
        &probe::probe_init(spec, instance),
        &["Names.v", "Init.v"],
        true,
        1,
    )?;
    for variant in spec.event_variants() {
        push_arm_probes(ws, &mut p, spec, plan, domain_bounds, instance, variant)?;
    }
    Ok(p)
}

fn push_arm_probes(
    ws: &CoreWorkspace,
    probes: &mut Vec<ProbeSpec>,
    spec: &PrintedCoreSpec,
    plan: &CorePlan,
    domain_bounds: &BTreeMap<String, FieldBounds>,
    instance: &str,
    variant: &super::printed_core::CoreVariant,
) -> Result<(), ReceiptError> {
    let arm = variant.name();
    let contract = plan
        .arm_contracts()
        .get(arm)
        .ok_or_else(|| ReceiptError::invalid(format!("missing contract for arm `{arm}`")))?;
    let reads_file = format!("Step_reads_{arm}.v");
    let cases_file = format!("Cases_{arm}.v");
    let cover_file = format!("Cover_{arm}.v");
    push_probe(
        ws,
        probes,
        &format!("Step_reads_{arm}"),
        &probe::probe_step_reads(spec, variant, contract, instance),
        &["Names.v", &reads_file],
        false,
        1,
    )?;
    push_probe(
        ws,
        probes,
        &format!("Cases_{arm}"),
        &probe::probe_cases(arm, instance),
        &["Names.v", &cases_file],
        true,
        1,
    )?;
    push_probe(
        ws,
        probes,
        &format!("Cover_{arm}"),
        &probe::probe_cover(spec, variant, contract, domain_bounds, instance),
        &["Names.v", &cases_file, &cover_file],
        false,
        1,
    )
}

/// Runs `probe_assumptions.v` alone and returns its `Outcome`.
pub(crate) fn run_assumptions_probe(
    ws: &CoreWorkspace,
    tool: &RocqTool,
    spec: &PrintedCoreSpec,
    instance: &str,
    axioms_text: &str,
    runner: Runner,
) -> Result<Outcome, ReceiptError> {
    let rel = ws.rel_probe("Assumptions");
    ws.write(&rel, probe::probe_assumptions(spec, instance).as_bytes())?;
    let job = tool.compile_with(ws.root(), ws.options(), &rel);
    let listed = listed_axioms(axioms_text);
    let mut result = Outcome::NotTried("Assumptions probe did not finish".to_owned());
    runner.run(vec![((), job)], |(), report| {
        let text = String::from_utf8_lossy(report.output());
        result = if let Some(fail) = Outcome::of_failure(report.end(), &text) {
            ws.keep_output("Assumptions", report.output())?;
            fail
        } else {
            let mut unused = 0_u64;
            interpret_verdict(
                Verdict::read(&text, &listed),
                false,
                &mut unused,
                ws,
                "Assumptions",
                report.output(),
            )?
        };
        Ok(Vec::new())
    })?;
    Ok(result)
}

/// Default runner helper for a gate's `jobs` and `caps`.
pub(crate) const fn make_runner(jobs: usize, caps: Caps) -> Runner {
    Runner::new(jobs, caps)
}
