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
    CheckCrate::new(generated(), synod_model(), "paxos_single", CONFIG).unwrap()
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
        "MessageCase::NextBallot { to, b } => next_ballot_record(oracle, (to, b)),",
        "fn next_ballot_record(oracle: &Oracle, (to, b): (Int, Int))",
        "(\"tag\", Value::str(\"NextBallot\")),",
        "(\"vdec\", vdec.alpha(oracle)?),",
        "MessageCase::Success { to, d } => success_record(oracle, (to, d)),",
    ] {
        assert!(message.contains(part), "{part} in\n{message}");
    }
    let event = file("src/alpha/event.rs");
    assert!(
        event.contains("use paxos_single::{Event, EventCase, Int, Set};"),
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

#[test]
fn prints_every_value_of_a_union_variant_by_variant() {
    let message = file("src/values/message.rs");
    for part in [
        "alpha.values(oracle, (\"Message\", Some(\"Message\")), 204, &values());",
        "    next_ballot_values(&mut all);\n    last_vote_values(&mut all);",
        // Each integer from one below the model's integers to one above, so the constructor
        // refuses some.
        "fn next_ballot_values(all: &mut Vec<Message>) {\n    for x0 in -2..=3 {\n        for x1 in \
         -2..=3 {\n            all.extend(Message::next_ballot(x0, x1));",
        "for x3 in -2..=3 {",
        "fn success_values(all: &mut Vec<Message>) {",
    ] {
        assert!(message.contains(part), "{part} in\n{message}");
    }
    let event = file("src/values/event.rs");
    for part in [
        "use super::combine::subsets;",
        "for x0 in subsets(0..=2) {",
        "fn send_last_vote_values(all: &mut Vec<Event>) {\n    all.push(Event::send_last_vote());\n}",
        "alpha.values(oracle, (\"Event\", Some(\"Event\")), 235, &values());",
    ] {
        assert!(event.contains(part), "{part} in\n{event}");
    }
}

#[test]
fn prints_every_value_of_an_enum() {
    let status = file("src/values/status.rs");
    assert!(status.contains("vec![Status::Idle, Status::Trying, Status::Polling]"));
    assert!(status.contains("alpha.values(oracle, (\"Status\", Some(\"Status\")), 3, &values());"));
}

#[test]
fn checks_init_node_the_primitives_the_small_types_and_lists_the_rest() {
    let root = file("src/values/mod.rs");
    let rows = [
        "alpha.init_nodes(oracle, 0..3, init_node);",
        "alpha.values(oracle, (\"bool\", None), 2, &[false, true]);",
        "alpha.values(oracle, (\"Int\", None), 4, &(-1..=2).collect::<Vec<Int>>());",
        "alpha.values(oracle, (\"Set\", None), 8, &subsets(0..=2));",
        "    status::check(&mut alpha, oracle);",
        "    vote_slot::check(&mut alpha, oracle);",
        "    local_event::check(&mut alpha, oracle);",
        "    message::check(&mut alpha, oracle);",
        "    event::check(&mut alpha, oracle);",
        "    ballot_decree_set::check(&mut alpha, oracle);",
        "(\"[VoteSlot; 3]\", None),\n        1000,\n        &arrays::<_, 3>(vote_slot::values()),",
        "(\"Option<Message>\", None),\n        205,\n        &options(message::values()),",
        "(\"[BallotDecreeSet; 3]\", None),\n        4096,\n        \
         &arrays::<_, 3>(ballot_decree_set::values()),",
        "skipped(&mut alpha);",
    ];
    let mut last = 0;
    for row in rows {
        let at = root.find(row).unwrap_or_else(|| panic!("{row} in\n{root}"));
        assert!(at > last, "{row} out of order in\n{root}");
        last = at;
    }
    for name in ["Node", "NodeOut", "MessageSet", "SynodCluster", "[Node; 3]"] {
        let skip = format!("alpha.skip(\"{name}\", \"more than 2^16 values\");");
        assert_eq!(root.matches(&skip).count(), 1, "{skip} in\n{root}");
    }
    assert_eq!(root.matches("alpha.skip(").count(), 5, "{root}");
    assert!(
        root.contains("use paxos_single::{init_node, Int};"),
        "{root}"
    );
    assert!(
        root.contains("use self::combine::{arrays, options, subsets};"),
        "{root}"
    );
    for module in [
        "ballot_decree_set",
        "combine",
        "event",
        "local_event",
        "message",
        "status",
        "vote_slot",
    ] {
        assert!(
            root.contains(&format!("mod {module};\n")),
            "{module} in\n{root}"
        );
    }
}

#[test]
fn prints_only_the_helpers_the_values_call() {
    let combine = file("src/values/combine.rs");
    assert!(combine.contains("use paxos_single::Set;"));
    for helper in [
        "pub(super) fn subsets(values: impl IntoIterator<Item = u32>)",
        "pub(super) fn sets<T: Copy, S>(",
        "pub(super) fn arrays<T: Copy, const N: usize>(",
        "pub(super) fn options<T>(",
    ] {
        assert!(combine.contains(helper), "{helper} in\n{combine}");
    }
    // `subsets(` holds `sets(`: a file that calls only `subsets` imports only it.
    assert!(
        file("src/values/event.rs").contains("use super::combine::subsets;\n"),
        "{}",
        file("src/values/event.rs")
    );
}

#[test]
fn enumerates_a_record_through_try_new_over_candidates_beyond_its_fields() {
    let slot = file("src/values/vote_slot.rs");
    for part in [
        "alpha.values(oracle, (\"VoteSlot\", Some(\"VoteSlot\")), 10, &values());",
        "    for x0 in [false, true] {\n        for x1 in -2..=3 {\n            for x2 in -2..=3 {\n                \
         all.extend(VoteSlot::try_new(x0, x1, x2));",
    ] {
        assert!(slot.contains(part), "{part} in\n{slot}");
    }
}

#[test]
fn enumerates_a_bitset_struct_through_try_from_elements_with_an_element_outside() {
    let set = file("src/values/ballot_decree_set.rs");
    for part in [
        "use super::combine::sets;",
        "alpha.values(oracle, (\"BallotDecreeSet\", None), 16, &values());",
        "            elements.push((x0, x1));",
        "    elements.push((-1, 0));\n    sets(&elements, BallotDecreeSet::try_from_elements)",
    ] {
        assert!(set.contains(part), "{part} in\n{set}");
    }
}

#[test]
fn runs_alpha_as_a_mode_and_the_checks_as_tests_of_the_crate() {
    let mode = file("src/types/check_mode/mod.rs");
    assert!(mode.contains("\"alpha\" => Some(Self::Alpha),"));
    let run = file("src/utils/run.rs");
    assert!(run.contains("let check = alpha_check(&oracle);"), "{run}");
    let manifest = file("Cargo.toml");
    for part in [
        "autotests = false",
        "[[test]]\nname = \"paxos_single_check_tests\"\npath = \"tests/mod.rs\"",
    ] {
        assert!(manifest.contains(part), "{part} in\n{manifest}");
    }
    let test = file("tests/utils/run_tests.rs");
    for part in [
        "use paxos_single_check::{run, CheckArgs, CheckMode, CheckReport};",
        "const BOUND: usize = 1000;",
        "let report = run_checks(&[\"alpha\"]);",
        "successors_agree(&run_checks(&[\"edges\", &format!(\"--max_states={BOUND}\")]));",
        "#[cfg_attr(\n    debug_assertions,\n    ignore = \"explores every reachable state: run \
         with --release\"\n)]\nfn every_reachable_state_has_the_successors_of_tla_rs() {",
    ] {
        assert!(test.contains(part), "{part} in\n{test}");
    }
    assert!(file("tests/mod.rs").contains("mod utils;"));
    assert!(file("tests/utils/mod.rs").contains("mod run_tests;"));
    let lib = file("src/lib.rs");
    assert!(lib.contains("AlphaCheck, AlphaCount, CheckArgs"), "{lib}");
}
