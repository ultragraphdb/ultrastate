// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{FnGroup, GenError, IntRange, Printer, RustType, TypeTable};

use crate::utils_tests::synod_model;

fn printer() -> Printer<'static> {
    let model = synod_model();
    Printer::new(model, TypeTable::read(model).unwrap()).unwrap()
}

fn ballot() -> RustType {
    RustType::Int(IntRange::new(0, 1))
}

#[test]
fn prints_an_operator_with_its_citation() {
    let mut p = printer();
    let (name, ty) = p.print_definition("Owner", &[ballot()]).unwrap();
    assert_eq!(name, "owner");
    assert_eq!(ty, RustType::Int(IntRange::new(0, 2)));
    let owner = &p.functions()[0];
    assert_eq!(
        owner.code(),
        "/// From `Owner` (SynodPriest.tla:69).\nfn owner(b: i32) -> i32 {\n    b.rem_euclid(N)\n}\n"
    );
    assert_eq!(owner.group(), FnGroup::Op);
    assert!(!owner.is_public());
}

#[test]
fn prints_a_definition_once() {
    let mut p = printer();
    let _first = p.print_definition("Owner", &[ballot()]).unwrap();
    let _again = p.print_definition("Owner", &[ballot()]).unwrap();
    assert_eq!(p.functions().len(), 1);
}

#[test]
fn prints_callees_before_their_callers() {
    let mut p = printer();
    let node = RustType::Struct("Node".to_owned());
    let (_, ty) = p.print_definition("MaxVoteDec", &[node]).unwrap();
    assert_eq!(ty, RustType::Int(IntRange::new(-1, 1)));
    let names: Vec<&str> = p.functions().iter().map(|f| f.name()).collect();
    assert_eq!(names, ["has_bal", "max_vote_bal", "max_vote_dec"]);
}

#[test]
fn prints_step_with_an_arm_per_event() {
    let mut p = printer();
    let params = [
        RustType::Struct("Node".to_owned()),
        RustType::Union("Event".to_owned()),
    ];
    let (name, ty) = p.print_definition("Step", &params).unwrap();
    assert_eq!(
        (name.as_str(), ty),
        ("step", RustType::Struct("NodeOut".to_owned()))
    );
    let arms = p
        .functions()
        .iter()
        .filter(|f| f.group() == FnGroup::Arm)
        .count();
    assert_eq!(arms, 14);
    let step = p
        .functions()
        .iter()
        .find(|f| f.group() == FnGroup::Step)
        .unwrap();
    assert!(step.is_public());
    assert!(
        step.code()
            .contains("pub fn step(s: Node, e: Event) -> NodeOut {\n    match e {\n")
    );
    let helpers: Vec<String> = p.helpers("", 8).into_iter().map(|(n, _)| n).collect();
    assert!(
        helpers.contains(&"at".to_owned()) && helpers.contains(&"narrow".to_owned()),
        "{helpers:?}"
    );
}

#[test]
fn refuses_an_unknown_definition() {
    let error = printer()
        .print_definition("NoSuchOperator", &[])
        .unwrap_err();
    assert!(matches!(error, GenError::Unsupported { .. }), "{error}");
}

#[test]
fn a_call_with_values_outside_the_instance_prints_another_of_equal_code_once() {
    let mut p = printer();
    let _owner = p.print_definition("Owner", &[ballot()]).unwrap();
    let wide = RustType::Int(IntRange::new(0, 100));
    let (name, ty) = p.print_definition("Owner", &[wide]).unwrap();
    assert_eq!(name, "owner");
    assert_eq!(ty, RustType::Int(IntRange::new(0, 2)));
    assert_eq!(p.functions().len(), 1);
}

#[test]
fn reads_the_type_table() {
    let p = printer();
    assert_eq!(p.table().int_range(), IntRange::new(-1, 2));
}
