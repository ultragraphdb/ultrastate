// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The Synod check crate against the committed `paxos_single_check`, and the code it prints for
//! each kind of type.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ultrastate_codegen::{CheckCrate, CrateWriter, GeneratedCrate, Generator, Provenance};

use crate::utils_tests::{bodies, repo, scratch, synod_model};

const CONFIG: &str = "../../spec/MCSynodCluster.cfg";

fn generated() -> &'static GeneratedCrate {
    static CRATE: OnceLock<GeneratedCrate> = OnceLock::new();
    CRATE.get_or_init(|| Generator::new(synod_model(), true).generate().unwrap())
}

fn check() -> CheckCrate<'static> {
    CheckCrate::new(generated(), "paxos_single", CONFIG).unwrap()
}

/// The body of the generated file `path`, formatted by the crate writer.
fn written() -> &'static [(PathBuf, String)] {
    static FILES: OnceLock<Vec<(PathBuf, String)>> = OnceLock::new();
    FILES.get_or_init(|| {
        let dir = scratch("check_crate_written");
        let provenance = Provenance::new("t", "S.tla", "c", true, "N = 3", "gen");
        let _report = CrateWriter::new(&dir)
            .write(&check().files(), &provenance)
            .unwrap();
        bodies(&dir)
    })
}

fn file(path: &str) -> &'static str {
    written()
        .iter()
        .find(|(p, _)| p == Path::new(path))
        .map(|(_, body)| body.as_str())
        .unwrap_or_else(|| panic!("no file {path}"))
}

#[test]
fn equals_the_committed_check_crate_below_every_header() {
    let committed = bodies(&repo().join("examples/paxos/paxos_simple/out/paxos_single_check"));
    let paths =
        |files: &[(PathBuf, String)]| files.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>();
    assert_eq!(paths(written()), paths(&committed));
    for ((path, a), (_, b)) in written().iter().zip(&committed) {
        assert_eq!(a, b, "{}", path.display());
    }
}

#[test]
fn names_the_crate_after_the_core_and_the_model_after_the_cluster() {
    assert_eq!(check().name(), "paxos_single_check");
    assert_eq!(check().model_name(), "SynodClusterModel");
    let manifest = file("Cargo.toml");
    assert!(manifest.contains("name = \"paxos_single_check\""));
    assert!(manifest.contains("paxos_single = { path = \"../paxos_single\" }"));
}

#[test]
fn substitutes_every_placeholder() {
    for (path, body) in written() {
        assert!(!body.contains("__"), "{}", path.display());
    }
    assert!(file("src/main.rs").contains("paxos_single_check::"));
}

#[test]
fn prints_a_struct_as_the_record_of_its_fields_by_their_spec_names() {
    let node = file("src/alpha/node.rs");
    let first = node.find("(\"me\", self.me().alpha(oracle)?)").unwrap();
    let tried = node
        .find("(\"lastTried\", self.last_tried().alpha(oracle)?)")
        .unwrap();
    let decree = node
        .find("(\"decree\", self.decree().alpha(oracle)?)")
        .unwrap();
    assert!(first < tried && tried < decree, "{node}");
    assert!(node.contains("Ok(oracle.record(vec!["));
}

#[test]
fn prints_an_enum_as_its_strings() {
    let status = file("src/alpha/status.rs");
    assert!(status.contains("fn alpha(&self, _: &Oracle)"));
    for arm in [
        "Status::Idle => \"idle\"",
        "Status::Trying => \"trying\"",
        "Status::Polling => \"polling\"",
    ] {
        assert!(status.contains(arm), "{arm} in\n{status}");
    }
}

#[test]
fn prints_a_union_as_the_record_of_its_tag_and_fields() {
    let message = file("src/alpha/message.rs");
    for part in [
        "Message::NextBallot { to, b } => next_ballot_record(oracle, (to, b)),",
        "fn next_ballot_record(oracle: &Oracle, (to, b): (Int, Int))",
        "(\"tag\", Value::str(\"NextBallot\")),",
        "(\"vdec\", vdec.alpha(oracle)?),",
        "Message::Success { to, d } => success_record(oracle, (to, d)),",
    ] {
        assert!(message.contains(part), "{part} in\n{message}");
    }
    let event = file("src/alpha/event.rs");
    assert!(
        event.contains("use paxos_single::{Event, Int, Set};"),
        "{event}"
    );
}

#[test]
fn prints_a_bitset_struct_as_the_set_of_its_elements() {
    let tuples = file("src/alpha/ballot_decree_set.rs");
    assert!(tuples.contains("Ok(Value::tuple(vec![x0.alpha(oracle)?, x1.alpha(oracle)?]))"));
    assert!(tuples.contains("oracle.set(elements)"));
    let messages = file("src/alpha/message_set.rs");
    assert!(messages.contains(".map(|x| x.alpha(oracle))"), "{messages}");
    assert!(messages.contains("oracle.set(elements)"));
}

#[test]
fn prints_the_state_as_one_value_per_variable_in_the_spec_order() {
    let state = file("src/alpha/synod_cluster.rs");
    let order = ["self.nodes()", "self.net()", "self.votes()"].map(|v| state.find(v).unwrap());
    assert!(order[0] < order[1] && order[1] < order[2], "{state}");
    assert!(state.contains("impl AlphaState for SynodCluster"));
}

#[test]
fn prints_the_primitives_once() {
    let root = file("src/alpha/mod.rs");
    for part in [
        "impl Alpha for bool",
        "impl Alpha for Set",
        "impl<T: Alpha, const N: usize> Alpha for [T; N]",
        "impl<T: Alpha> Alpha for Option<T>",
        "Ok(Value::Int(i32::from(*self)))",
        "impl Alpha for i32",
    ] {
        assert_eq!(root.matches(part).count(), 1, "{part} in\n{root}");
    }
}

#[test]
fn prints_the_model_of_the_cluster() {
    let model = file("src/types/synod_cluster_model/mod.rs");
    for part in [
        "pub const CONFIG: &'static str = \"../../spec/MCSynodCluster.cfg\";",
        "pub const VARIABLES: [&'static str; 3] = [\"nodes\", \"net\", \"votes\"];",
        "vec![SynodCluster::init()]",
        "actions.extend(state.actions());",
        "last_state.next(action)",
        "Property::always(\"Consistent\", |_, s: &SynodCluster| {",
        "s.consistent()",
    ] {
        assert!(model.contains(part), "{part} in\n{model}");
    }
}

#[test]
fn observes_expansions_with_both_checks() {
    let steps = file("src/types/step_agreement/step_agreement_observer.rs");
    assert!(steps.contains("impl ExpansionObserver<SynodClusterModel> for StepAgreement"));
    assert!(steps.contains("state.nodes().get(i)"));
    let edges = file("src/types/successor_sets/successor_sets_observer.rs");
    assert!(edges.contains("impl ExpansionObserver<SynodClusterModel> for SuccessorSets"));
    let run = file("src/utils/run.rs");
    assert!(
        run.contains("oracle.variables() != SynodClusterModel::VARIABLES"),
        "{run}"
    );
}
