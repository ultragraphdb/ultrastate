// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_tla::{LoadError, TlaModel};

use crate::utils_tests::fixture;
use crate::utils_tests::process::in_own_process;
use crate::utils_tests::raft_models;

fn pick(configs: &[&str]) -> Result<Vec<TlaModel>, LoadError> {
    let configs: Vec<PathBuf> = (configs.iter())
        .map(|name| fixture(&format!("configurations/{name}.cfg")))
        .collect();
    TlaModel::load_configurations(&fixture("configurations/Pick.tla"), &[], &configs)
}

#[test]
fn the_configurations_of_one_root_load_together_in_their_order() {
    let name = "the_configurations_of_one_root_load_together_in_their_order";
    let _mb = in_own_process(module_path!(), name, || {
        let models = raft_models();
        let sizes: Vec<&str> = (models.iter())
            .map(|model| model.constant("N").unwrap().value())
            .collect();
        assert_eq!(sizes, ["2", "3"]);
        assert_eq!(models[1].constant("Buggy").unwrap().value(), "TRUE");
        // The process holds them, and gives them again.
        let again = raft_models();
        assert_eq!(again.len(), 2);
        assert!(models[0].module().definition("EndsWithItsTerm").is_some());
    });
}

#[test]
fn configurations_that_order_strings_differently_are_refused() {
    let name = "configurations_that_order_strings_differently_are_refused";
    let _mb = in_own_process(module_path!(), name, || {
        let Err(LoadError::SecondModel { held, requested }) = pick(&["Number", "Word"]) else {
            panic!("a number and a string were loaded together");
        };
        assert!(held.ends_with("Number.cfg"), "{held}");
        assert!(requested.ends_with("Word.cfg"), "{requested}");
    });
}

#[test]
fn a_process_that_holds_other_models_refuses_more() {
    let name = "a_process_that_holds_other_models_refuses_more";
    let _mb = in_own_process(module_path!(), name, || {
        let models = pick(&["Number"]).unwrap();
        assert_eq!(models.len(), 1);
        let Err(LoadError::SecondModel { .. }) = pick(&["Word"]) else {
            panic!("a second set of configurations was loaded");
        };
        let Err(LoadError::SecondModel { .. }) = TlaModel::load(&fixture("Counter.cfg")) else {
            panic!("a model was loaded beside the configurations");
        };
    });
}

#[test]
fn a_missing_configuration_is_an_error_of_loading() {
    let name = "a_missing_configuration_is_an_error_of_loading";
    let _mb = in_own_process(module_path!(), name, || {
        let Err(LoadError::Load(_)) = pick(&["Missing"]) else {
            panic!("a missing configuration was loaded");
        };
    });
}
