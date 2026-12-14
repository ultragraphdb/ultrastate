// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 04:03:15 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 5bf2d9ac5b8b6431615272e7a29db50d798c2768f71aa092b541d021e704ae13

//! A run of the checks: the exploration of the cluster, with the check its mode names
//! observing every state expanded.

use ultrastate_sweep::{Checker, CheckerBuilder, ExpansionObserver, Model, NoObserver};
use ultrastate_tla::{Oracle, TlaModel};

use crate::{
    CheckArgs, CheckError, CheckMode, CheckReport, StepAgreement, SuccessorSets, SynodClusterModel,
};

/// Runs the checks `args` describe and reports what they found. The oracle's model, loaded
/// from `args.config()`, is the one model the process holds.
///
/// # Errors
/// [`CheckError::Load`] when the model does not load, [`CheckError::Oracle`] when the oracle
/// cannot be built on it, and [`CheckError::Variables`] when its variables are not the
/// cluster's.
pub fn run(args: &CheckArgs) -> Result<CheckReport, CheckError> {
    match args.mode() {
        CheckMode::Plain => Ok(CheckReport::new(
            args,
            &explore(args, NoObserver::default()),
        )),
        CheckMode::Steps => {
            let steps = StepAgreement::new(oracle(args)?);
            let checker = explore(args, steps.clone());
            Ok(CheckReport::new(args, &checker)
                .with_failure(steps.failure())
                .with_pairs(steps.applied(), steps.checked()))
        }
        CheckMode::Edges => {
            let edges = SuccessorSets::new(oracle(args)?);
            edges.check_init(&SynodClusterModel::default().init_states());
            let checker = explore(args, edges.clone());
            Ok(CheckReport::new(args, &checker)
                .with_edges(edges.counts())
                .with_failure(edges.failure()))
        }
    }
}

/// The oracle of the model `args.config()` names, whose variables are the cluster's.
fn oracle(args: &CheckArgs) -> Result<Oracle, CheckError> {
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
