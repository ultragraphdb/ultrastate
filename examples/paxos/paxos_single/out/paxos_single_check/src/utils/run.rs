// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 00:17:05 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_single/spec/SynodPriest.tla
// Inputs:     sha256 678ed0989fe3ff484990a865a77d2e6439fc2914a35d457492ea32a926c2b8b2
// Commit:     65ff988fd01a (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_single/spec examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg examples/paxos/paxos_single/out
// Content:    sha256 80be12afbafc1816a7ebcd9f6eb5996d82360555f7359c8836014ba5a655154c

//! A run of one check: the exploration of the cluster, with the check its mode names observing
//! every state expanded, or, without an exploration, step agreement on the pairs the obligations
//! admit or α on its own.

use std::time::Instant;

use ultrastate_sweep::{Checker, CheckerBuilder, ExpansionObserver, Model, NoObserver};
use ultrastate_tla::{Oracle, TlaModel};

use crate::values::alpha_check;
use crate::{
    CheckArgs, CheckError, CheckMode, CheckReport, ObligationSteps, StepAgreement, SuccessorSets,
    SynodClusterModel,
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
            edges.check_init(&SynodClusterModel::default().init_states());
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
pub(crate) fn oracle(args: &CheckArgs) -> Result<Oracle, CheckError> {
    let oracle = Oracle::new(&TlaModel::load(args.config())?)?;
    if oracle.variables() != SynodClusterModel::VARIABLES {
        return Err(CheckError::Variables {
            expected: SynodClusterModel::VARIABLES.map(str::to_owned).to_vec(),
            found: oracle.variables().to_vec(),
        });
    }
    Ok(oracle)
}

/// The joined breadth-first exploration of the cluster on `args.threads()` threads, within
/// `args.max_states()`, shown to `observer`.
fn explore<O>(args: &CheckArgs, observer: O) -> Checker<SynodClusterModel>
where
    O: ExpansionObserver<SynodClusterModel> + Send + Sync + 'static,
{
    let builder = CheckerBuilder::new(SynodClusterModel::default()).threads(args.threads());
    let builder = match args.max_states() {
        Some(max) => builder.max_states(max),
        None => builder,
    };
    builder.observer(observer).spawn_bfs().join()
}
