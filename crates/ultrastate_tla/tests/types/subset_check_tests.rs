// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, Refusal, SubsetCheck, TlaModule};

use crate::utils_tests::{fixture, synod_spec};

/// The refusals of the fixture node specification `name`.
fn refusals(name: &str) -> Vec<(Refusal, Option<Location>)> {
    let module = TlaModule::read(&fixture(&format!("{name}.tla"))).unwrap();
    let check = SubsetCheck::node(&module);
    assert_eq!(check.is_accepted(), check.refusals().is_empty());
    check
        .refusals()
        .iter()
        .map(|error| (error.refusal().clone(), error.location().cloned()))
        .collect()
}

/// The single refusal of the fixture `name`, at `line` of the fixture module.
fn refused_once(name: &str, refusal: &Refusal, line: usize) {
    let found = refusals(name);
    assert_eq!(found.len(), 1, "{name}: {found:?}");
    let (actual, location) = &found[0];
    assert_eq!(actual, refusal);
    let location = location.as_ref().unwrap();
    assert_eq!((location.module(), location.line()), (name, line));
}

#[test]
fn the_synod_priest_is_in_tla_core() {
    let module = TlaModule::read(&synod_spec().join("SynodPriest.tla")).unwrap();
    assert_eq!(SubsetCheck::node(&module).refusals(), &[]);
}

#[test]
fn the_synod_cluster_is_in_cluster_tla_core() {
    let module = TlaModule::read(&synod_spec().join("SynodCluster.tla")).unwrap();
    assert_eq!(SubsetCheck::cluster(&module).refusals(), &[]);
}

#[test]
fn the_accepted_fixture_is_in_tla_core() {
    assert_eq!(refusals("Accepted"), vec![]);
}

#[test]
fn an_unbounded_field_is_refused_by_field_and_domain() {
    let refusal = Refusal::UnboundedField {
        field: "count".to_owned(),
        domain: "Nat".to_owned(),
    };
    refused_once("UnboundedField", &refusal, 4);
}

#[test]
fn an_unbounded_domain_is_refused() {
    refused_once(
        "UnboundedDomain",
        &Refusal::UnboundedDomain("Int".to_owned()),
        10,
    );
}

#[test]
fn a_duplicate_tag_is_refused() {
    refused_once("DuplicateTag", &Refusal::DuplicateTag("Inc".to_owned()), 6);
}

#[test]
fn a_primed_variable_is_refused_with_the_variable() {
    let found = refusals("PrimedVariable");
    let kinds: Vec<&Refusal> = found.iter().map(|(refusal, _)| refusal).collect();
    assert_eq!(
        kinds,
        vec![&Refusal::StateVariable("x".to_owned()), &Refusal::Primed]
    );
    assert_eq!(found[1].1.as_ref().map(Location::line), Some(11));
}

#[test]
fn enabled_is_refused() {
    let found = refusals("Enabled");
    assert!(found.iter().any(|(refusal, location)| {
        refusal == &Refusal::Enabled && location.as_ref().map(Location::line) == Some(11)
    }));
}

#[test]
fn a_temporal_operator_is_refused() {
    refused_once("Temporal", &Refusal::Temporal("[]".to_owned()), 10);
}

#[test]
fn recursion_is_refused() {
    refused_once("Recursion", &Refusal::Recursion("Down".to_owned()), 8);
}

#[test]
fn an_unbounded_quantifier_is_refused() {
    refused_once("UnboundedQuantifier", &Refusal::UnboundedQuantifier, 10);
}

#[test]
fn an_unbounded_choose_is_refused() {
    refused_once("UnboundedChoose", &Refusal::UnboundedChoose, 10);
}

#[test]
fn a_missing_definition_is_refused_without_a_location() {
    assert_eq!(
        refusals("MissingDefinition"),
        vec![(Refusal::MissingDefinition("InitNode".to_owned()), None)]
    );
}

#[test]
fn a_cluster_with_enabled_is_refused() {
    let module = TlaModule::read(&fixture("ClusterEnabled.tla")).unwrap();
    let check = SubsetCheck::cluster(&module);
    let kinds: Vec<&Refusal> = check
        .refusals()
        .iter()
        .map(|error| error.refusal())
        .collect();
    assert_eq!(kinds, vec![&Refusal::Enabled]);
}

#[test]
fn a_cluster_module_is_not_a_node_specification() {
    let module = TlaModule::read(&fixture("Counter.tla")).unwrap();
    let check = SubsetCheck::node(&module);
    let missing: Vec<&Refusal> = check
        .refusals()
        .iter()
        .map(|error| error.refusal())
        .collect();
    assert!(missing.contains(&&Refusal::StateVariable("count".to_owned())));
    assert!(missing.contains(&&Refusal::MissingDefinition("Step".to_owned())));
}

#[test]
fn every_refused_construct_of_the_walk_is_named() {
    let found = refusals("WalkCases");
    let kinds: Vec<String> = found
        .iter()
        .map(|(refusal, _)| refusal.to_string())
        .collect();
    let expected = [
        "the state variable v in a node specification; its step is a pure operator",
        "the field name ranges over STRING, which has no upper bound",
        "the field log ranges over Seq, which has no upper bound",
        "an operator passed as an argument",
        "an operator passed as an argument",
        "the operator G",
        "the domain STRING has no upper bound",
    ];
    for refusal in expected {
        assert!(
            kinds.iter().any(|kind| kind == refusal),
            "{refusal} in {kinds:?}"
        );
    }
}

#[test]
fn temporal_formulas_are_refused_in_a_cluster() {
    let module = TlaModule::read(&fixture("ClusterTemporal.tla")).unwrap();
    let check = SubsetCheck::cluster(&module);
    let kinds: Vec<String> = check
        .refusals()
        .iter()
        .map(|error| error.refusal().to_string())
        .collect();
    // `[][A]_v` is two operators: the box action inside `[]`.
    let expected = [
        "the temporal operator [A]_v",
        "the temporal operator []",
        "the temporal operator <<A>>_v",
        "the temporal operator WF_v or SF_v",
    ];
    assert_eq!(kinds, expected);
}
