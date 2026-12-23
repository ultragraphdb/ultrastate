// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

pub mod process;
#[path = "../../../ultrastate_reads/tests/utils_tests/refused_errors.rs"]
pub mod refused_errors;
pub mod synod_values;

use std::path::PathBuf;
use std::sync::OnceLock;

use ultrastate_tla::{Location, Obligations, Refusal, SpecPaths, SubsetCheck, TlaModel, TlaModule};

/// The folders of the single-decree Synod example.
pub fn synod_paths() -> SpecPaths {
    let example =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/paxos/paxos_single");
    SpecPaths::read(&example).unwrap()
}

/// The folder of the single-decree Synod specification.
pub fn synod_spec() -> PathBuf {
    synod_paths().spec().to_path_buf()
}

/// The fixture module or configuration `file`.
pub fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

/// The checked Synod model, `MCSynodCluster.cfg`: the one model this test process holds.
pub fn synod_model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL
        .get_or_init(|| TlaModel::load(&synod_paths().config().join("MCSynodCluster.cfg")).unwrap())
}

/// The refusals of the fixture node specification `name`, each with its location.
pub fn node_refusals(name: &str) -> Vec<(Refusal, Option<Location>)> {
    let module = TlaModule::read(&fixture(&format!("{name}.tla"))).unwrap();
    let check = SubsetCheck::node(&module);
    assert_eq!(check.is_accepted(), check.refusals().is_empty());
    check
        .refusals()
        .iter()
        .map(|error| (error.refusal().clone(), error.location().cloned()))
        .collect()
}

/// The refusals of the fixture node specification `name`, each as its text and the line of the
/// fixture module it stands at.
pub fn refusal_lines(name: &str) -> Vec<(String, usize)> {
    node_refusals(name)
        .into_iter()
        .map(|(refusal, location)| {
            let location = location.unwrap();
            assert_eq!(location.module(), name);
            (refusal.to_string(), location.line())
        })
        .collect()
}

/// The fields the arm `tag` of `obligations` reads.
pub fn reads<'o>(obligations: &'o Obligations<'_>, tag: &str) -> Vec<&'o str> {
    let arm = obligations.arms().iter().find(|arm| arm.tag() == tag);
    arm.unwrap().reads().iter().map(String::as_str).collect()
}

/// The models of the raft example at its configurations `Two.cfg` and `ThreeBuggy.cfg`, loaded
/// together.
pub fn raft_models() -> Vec<TlaModel> {
    let example =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/raft/raft_transfer");
    let rocq = example.join("rocq");
    let spec = example.join("spec");
    let configs = ["Two", "ThreeBuggy"].map(|name| rocq.join(format!("config/{name}.cfg")));
    TlaModel::load_configurations(
        &rocq.join("RaftTransferInvariant.tla"),
        &[spec.join("lib"), spec],
        &configs,
    )
    .unwrap()
}
