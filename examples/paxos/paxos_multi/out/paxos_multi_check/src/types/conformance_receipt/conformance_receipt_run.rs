// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 02:36:13 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla (ultrastate 8ff7e12dc89a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 959a8ea66bf3826c1213153fd875975031c2b83d408ad11b31c898731826edb3

//! The run of a `ConformanceReceipt`: every check, in full.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ultrastate_sweep::Model;
use ultrastate_tla::{ModelCheck, ObligationReport, Obligations, TlaModel};

use super::ConformanceReceipt;
use crate::utils::sources::{commit, content_values, header_values, reference_files, sha256};
use crate::{
    run, CheckArgs, CheckError, CheckMode, CheckReport, ControlRun, ObligationSteps,
    ParliamentClusterModel,
};

/// The header lines of the generated files a receipt names, with the files that carry each
/// value.
const HEADERS: [&str; 4] = ["Generator", "Parser", "Source", "Obligations"];

impl ConformanceReceipt {
    /// Runs every check of the receipt `args` describe, each on every reachable state or on
    /// every pair the obligations admit, and shows each one's report to `shown` as it ends: α,
    /// the obligations' verdicts, step agreement on their pairs, the control when `args` names
    /// one, step agreement on the exploration, `tla-rs`'s model check of the cluster
    /// specification, and the successor sets. Each check loads the model of `args` again, and
    /// the load fails if its files changed since the first; the control runs in processes of
    /// its own.
    ///
    /// # Errors
    /// The [`CheckError`] of a check that cannot run: the model does not load, the oracle
    /// cannot be built on it, its variables are not the cluster's, or the obligations cannot
    /// read its types.
    pub fn run(args: &CheckArgs, mut shown: impl FnMut(&str)) -> Result<Self, CheckError> {
        let model = TlaModel::load(args.config())?;
        let mut times = Vec::new();
        let alpha = checked(args, CheckMode::Alpha, &mut shown, &mut times)?;
        let (obligations, budget) = obligations(&model, args, &mut shown, &mut times)?;
        let obligation_steps = checked(args, CheckMode::ObligationSteps, &mut shown, &mut times)?;
        let control = args.control().map(|binary| {
            let control_started = Instant::now();
            let control = ControlRun::run(binary, args.config());
            times.push(("control", control_started.elapsed()));
            let failures = control.failures();
            let verdict = if failures.is_empty() {
                "caught".to_owned()
            } else {
                failures.join("\n")
            };
            shown(&format!("control {}: {verdict}\n", control.name()));
            control
        });
        let steps = checked(args, CheckMode::Steps, &mut shown, &mut times)?;
        let check_started = Instant::now();
        let model_check = ModelCheck::run(&model, args.threads());
        times.push(("tla-rs", check_started.elapsed()));
        shown(&format!(
            "tla-rs: {}, {:?} distinct states, {:?} generated, depth {:?}\n",
            model_check.status(),
            model_check.distinct(),
            model_check.generated(),
            model_check.depth()
        ));
        let edges = checked(args, CheckMode::Edges, &mut shown, &mut times)?;
        let crates = [
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../paxos_multi"),
            PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        ];
        let cluster = ParliamentClusterModel::default();
        let paper = args.config().parent().map(|spec| spec.join("../paper"));
        Ok(Self {
            config: args.config().to_path_buf(),
            file: args.receipt().map(Path::to_path_buf).unwrap_or_default(),
            constants: model.constants().iter().map(ToString::to_string).collect(),
            digests: digests(&model, args.config()),
            headers: HEADERS
                .iter()
                .map(|key| (*key, header_values(&crates, key)))
                .collect(),
            content: content_digest(&crates),
            references: paper.map(|p| reference_files(&p)).unwrap_or_default(),
            commit: commit(&crates[1], &[crates[0].clone(), crates[1].clone()]),
            model_check,
            obligations,
            budget,
            replaced: model.overrides("NodeOut"),
            alpha,
            obligation_steps,
            steps,
            edges,
            control,
            initial_states: cluster.init_states().len(),
            properties: cluster.properties().iter().map(|p| p.name()).collect(),
            threads: args.threads(),
            times,
        })
    }
}

/// The obligations' verdicts on `model`, with the settings of `ObligationSteps::settings` on
/// the threads of `args`, shown to `shown`, their time kept in `times`; and their budget.
fn obligations(
    model: &TlaModel,
    args: &CheckArgs,
    shown: &mut impl FnMut(&str),
    times: &mut Vec<(&'static str, Duration)>,
) -> Result<(Result<ObligationReport, String>, u64), CheckError> {
    let started = Instant::now();
    let settings = ObligationSteps::settings(args.threads());
    let budget = settings.budget();
    let obligations = Obligations::new(model, settings)?
        .check()
        .map_err(|error| error.to_string());
    times.push(("obligations", started.elapsed()));
    shown(&match &obligations {
        Ok(report) => format!("obligations: {} arms hold\n", report.arms().len()),
        Err(error) => format!("obligations: {error}\n"),
    });
    Ok((obligations, budget))
}

/// The report of the check `mode` of `args`, shown to `shown`, its time kept in `times`.
fn checked(
    args: &CheckArgs,
    mode: CheckMode,
    shown: &mut impl FnMut(&str),
    times: &mut Vec<(&'static str, Duration)>,
) -> Result<CheckReport, CheckError> {
    let report = run(&args.with_mode(mode))?;
    shown(&format!("{report}\n"));
    times.push((mode.name(), report.elapsed().unwrap_or_default()));
    Ok(report)
}

/// The SHA-256 of the configuration `config`'s bytes, by its file name, then of the text of
/// each module `model` reads besides `tla-rs`'s standard ones, by module name.
fn digests(model: &TlaModel, config: &Path) -> Vec<(String, String)> {
    let file = config
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let bytes = std::fs::read(config).unwrap_or_default();
    let modules = model.module().sources().into_iter();
    std::iter::once((file, sha256(&bytes)))
        .chain(modules.map(|(name, text)| (name.to_owned(), sha256(text.as_bytes()))))
        .collect()
}

/// The number of generated files of `crates` and the SHA-256 of their `Content:` values, one
/// per line in path order: equal exactly when the code below every header is.
fn content_digest(crates: &[PathBuf]) -> (usize, String) {
    let values = content_values(crates);
    (values.len(), sha256(values.join("\n").as_bytes()))
}
