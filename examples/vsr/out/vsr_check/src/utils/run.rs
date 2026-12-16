// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 c235d87032af8ec257e1ab71d4d1faa4a0d70a2da0311354610f8cf09f68191d

//! A run of one check: the exploration of the cluster, with the check its mode names observing
//! every state expanded, or, without an exploration, step agreement on the pairs the obligations
//! admit or α on its own.

use std::time::Instant;

use ultrastate_sweep::{Checker, CheckerBuilder, ExpansionObserver, Model, NoObserver};
use ultrastate_tla::{Oracle, TlaModel};

use crate::values::alpha_check;
use crate::{
    CheckArgs, CheckError, CheckMode, CheckReport, ObligationSteps, StepAgreement, SuccessorSets,
    VsrClusterModel,
};

/// Runs the check `args` describe and reports what it found. The oracle's model, loaded from
/// `args.config()`, is the one model the process holds.
///
/// # Errors
/// [`CheckError::Load`] when the model does not load, [`CheckError::Oracle`] when the oracle
/// cannot be built on it, [`CheckError::Variables`] when its variables are not the cluster's,
/// [`CheckError::Obligations`] when the obligations' pairs cannot be visited, and
/// [`CheckError::Usage`] for the mode `receipt`, which
/// [`ConformanceReceipt::run`](crate::ConformanceReceipt::run) runs.
pub fn run(args: &CheckArgs) -> Result<CheckReport, CheckError> {
    match args.mode() {
        CheckMode::Plain => Ok(CheckReport::new(
            args,
            &explore(args, NoObserver::default()),
        )),
        CheckMode::Steps => {
            let oracle = oracle(args)?;
            let constants = oracle.model().constants().to_vec();
            let steps = StepAgreement::new(oracle);
            let checker = explore(args, steps.clone());
            Ok(CheckReport::new(args, &checker)
                .with_model(&constants)
                .with_failure(steps.failure())
                .with_pairs(steps.applied(), steps.checked())
                .with_observed(steps.shown()))
        }
        CheckMode::Edges => {
            let oracle = oracle(args)?;
            let constants = oracle.model().constants().to_vec();
            let edges = SuccessorSets::new(oracle);
            edges.check_init(&VsrClusterModel::default().init_states());
            let checker = explore(args, edges.clone());
            Ok(CheckReport::new(args, &checker)
                .with_model(&constants)
                .with_failure(edges.failure())
                .with_edges(edges.counts()))
        }
        CheckMode::ObligationSteps => {
            let oracle = oracle(args)?;
            let started = Instant::now();
            let steps = ObligationSteps::run(&oracle, args.threads())?;
            Ok(CheckReport::of_obligations(args, steps, started.elapsed())
                .with_model(oracle.model().constants()))
        }
        CheckMode::Alpha => {
            let oracle = oracle(args)?;
            let started = Instant::now();
            let check = alpha_check(&oracle);
            Ok(CheckReport::of_alpha(args, check, started.elapsed())
                .with_model(oracle.model().constants()))
        }
        CheckMode::Receipt => Err(CheckError::Usage(
            "the mode receipt runs every check: ConformanceReceipt::run".to_owned(),
        )),
    }
}

/// The oracle of the model `args.config()` names, whose variables are the cluster's.
fn oracle(args: &CheckArgs) -> Result<Oracle, CheckError> {
    let oracle = Oracle::new(&TlaModel::load(args.config())?)?;
    if oracle.variables() != VsrClusterModel::VARIABLES {
        return Err(CheckError::Variables {
            expected: VsrClusterModel::VARIABLES.map(str::to_owned).to_vec(),
            found: oracle.variables().to_vec(),
        });
    }
    Ok(oracle)
}

/// The joined breadth-first exploration of the cluster on `args.threads()` threads, within
/// `args.max_states()`, shown to `observer`.
fn explore<O>(args: &CheckArgs, observer: O) -> Checker<VsrClusterModel>
where
    O: ExpansionObserver<VsrClusterModel> + Send + Sync + 'static,
{
    let builder = CheckerBuilder::new(VsrClusterModel::default()).threads(args.threads());
    let builder = match args.max_states() {
        Some(max) => builder.max_states(max),
        None => builder,
    };
    builder.observer(observer).spawn_bfs().join()
}
