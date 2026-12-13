// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use tla_tools_resolve::{DefBody, DefId};
use ultrastate_tla::{LoadError, ModelConstant, TlaModel};

use crate::utils_tests::synod_model;

#[test]
fn the_model_binds_the_constants_of_its_configuration() {
    let model = synod_model();
    let constants: Vec<String> = model
        .constants()
        .iter()
        .map(ModelConstant::to_string)
        .collect();
    assert_eq!(
        constants,
        ["N = 3", "MaxBallot = 1", "MaxDecree = 1", "Buggy = FALSE"]
    );
    assert_eq!(model.constant("N").map(ModelConstant::value), Some("3"));
    assert!(model.constant("Nothing").is_none());
    assert!(model.module().root().ends_with("MCSynodCluster.tla"));
}

#[test]
fn a_definition_evaluates_to_its_value() {
    let model = synod_model();
    let priest = model.module().definition("Priest").unwrap();
    assert_eq!(model.eval_definition(priest).unwrap().to_string(), "0..2");
    let step = model.module().definition("Step").unwrap();
    assert!(model.eval_definition(step).is_err());
}

#[test]
fn an_expression_of_another_definition_is_not_evaluated() {
    let model = synod_model();
    let module = model.module();
    let ballot = module.definition("Ballot").unwrap();
    let priest = &module.spec().def(module.definition("Priest").unwrap()).body;
    let DefBody::Expr(body) = priest else {
        panic!("body")
    };
    assert_eq!(
        model.eval_in(ballot, body).unwrap_err(),
        "the expression is not part of Ballot"
    );
}

#[test]
fn an_expression_of_a_nested_definition_is_an_error() {
    let model = synod_model();
    let spec = model.module().spec();
    let index = spec
        .defs
        .iter()
        .position(|def| def.name.as_str() == "mb" && def.depth > 0)
        .unwrap();
    let mb = DefId(u32::try_from(index).unwrap());
    let DefBody::Expr(body) = &spec.def(mb).body else {
        panic!("mb")
    };
    assert_eq!(
        model.eval_in(mb, body).unwrap_err(),
        "mb is defined inside another definition"
    );
}

#[test]
fn another_configuration_is_refused_once_a_model_is_held() {
    let _held = synod_model();
    let Err(error) = TlaModel::load(Path::new("/nonexistent/Missing.cfg")) else {
        panic!("loaded")
    };
    let LoadError::SecondModel { held, requested } = error else {
        panic!("{error}")
    };
    assert!(held.ends_with("MCSynodCluster.cfg"));
    assert_eq!(requested, "/nonexistent/Missing.cfg");
}
