// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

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
    let tla_tools_resolve_body = &module.spec().def(module.definition("Priest").unwrap()).body;
    let tla_tools_resolve::DefBody::Expr(body) = tla_tools_resolve_body else {
        panic!("body")
    };
    assert!(
        model
            .eval_in(ballot, body)
            .unwrap_err()
            .contains("is not part of Ballot")
    );
}

#[test]
fn a_missing_configuration_is_a_load_error() {
    let Err(error) = TlaModel::load(Path::new("/nonexistent/Missing.cfg")) else {
        panic!("loaded")
    };
    assert!(matches!(
        error,
        LoadError::Load(_) | LoadError::SecondModel { .. }
    ));
}
