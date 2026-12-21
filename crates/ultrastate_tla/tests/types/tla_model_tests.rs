// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::{Path, PathBuf};

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};
use ultrastate_tla::{LoadError, ModelCheck, ModelConstant, Oracle, TlaModel, Value};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::{fixture, synod_model};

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
fn the_model_names_the_claims_its_configuration_checks() {
    let model = synod_model();
    assert_eq!(
        model.invariants(),
        ["TypeOK", "Consistent", "OutcomeChosen"]
    );
    assert_eq!(model.properties(), ["VotingSpec"]);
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
fn an_expression_of_a_nested_definition_that_reads_its_parent_is_an_error() {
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
        "mb is defined inside another definition, whose locals the expression reads"
    );
}

/// The `LET` definition `name` of the fixture `LetSets`, not of a standard module.
fn let_def(model: &TlaModel, name: &str) -> DefId {
    let spec = model.module().spec();
    let root = spec.def(model.module().definition("Step").unwrap()).module;
    let index = spec
        .defs
        .iter()
        .position(|def| def.name.as_str() == name && def.depth > 0 && def.module == root)
        .unwrap();
    DefId(u32::try_from(index).unwrap())
}

/// The body of the definition `def`.
fn body_of(model: &TlaModel, def: DefId) -> &Expr {
    let DefBody::Expr(body) = &model.module().spec().def(def).body else {
        panic!("{def:?}")
    };
    body
}

/// The set `body` reads: the bound set of a function, or `body` itself.
fn set_in(body: &Expr) -> &Expr {
    if let ExprKind::Function { bounds, .. } = &body.kind {
        &bounds[0].set
    } else {
        body
    }
}

#[test]
fn an_expression_of_a_nested_definition_that_reads_no_frame_around_it_evaluates() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_expression_of_a_nested_definition_that_reads_no_frame_around_it_evaluates",
        || {
            let model = fixture_model("LetSets");
            let f = let_def(&model, "F");
            let set = set_in(body_of(&model, f));
            assert_eq!(model.eval_in(f, set).unwrap().to_string(), "0..1");
            // A set filter binds its variable in the frame of Low, zero frames up.
            let low = let_def(&model, "Low");
            let filter = body_of(&model, low);
            assert_eq!(model.eval_in(low, filter).unwrap().to_string(), "{0}");
        },
    );
}

#[test]
fn an_expression_of_a_nested_definition_that_reads_a_frame_around_it_is_an_error() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_expression_of_a_nested_definition_that_reads_a_frame_around_it_is_an_error",
        || {
            let model = fixture_model("LetSets");
            // G reads e, H the LET definition F, K a LAMBDA, T an operator parameter of Twice
            // applied, P one passed on.
            for name in ["G", "H", "K", "T", "P"] {
                let def = let_def(&model, name);
                assert_eq!(
                    model
                        .eval_in(def, set_in(body_of(&model, def)))
                        .unwrap_err(),
                    format!(
                        "{name} is defined inside another definition, whose locals the expression reads"
                    ),
                    "{name}"
                );
            }
        },
    );
}

#[test]
pub fn another_configuration_is_refused_once_a_model_is_held() {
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

#[test]
pub fn a_model_whose_files_changed_is_refused_once_it_is_held() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_model_whose_files_changed_is_refused_once_it_is_held",
        || {
            let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
                .join(format!("changed_model_{}", std::process::id()));
            std::fs::create_dir_all(&folder).unwrap();
            for file in ["Counter.tla", "Counter.cfg"] {
                let _bytes = std::fs::copy(fixture(file), folder.join(file)).unwrap();
            }
            let config = folder.join("Counter.cfg");
            let _held = TlaModel::load(&config).unwrap();
            let module = folder.join("Counter.tla");
            let text = std::fs::read_to_string(&module).unwrap();
            std::fs::write(&module, text.replace("====", "Other == 1\n====")).unwrap();
            let Err(error) = TlaModel::load(&config) else {
                panic!("a changed model loaded")
            };
            std::fs::remove_dir_all(&folder).unwrap();
            assert!(matches!(&error, LoadError::Changed(_)), "{error}");
        },
    );
}

#[test]
fn the_tla_rs_commit_is_the_workspace_pin() {
    let manifest =
        std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml"))
            .unwrap();
    let pins: Vec<&str> = manifest
        .lines()
        .filter(|line| line.starts_with("tla-tools-"))
        .filter_map(|line| line.split("rev = \"").nth(1))
        .map(|rest| rest.trim_end_matches("\" }"))
        .collect();
    assert_eq!(pins.len(), 5, "{pins:?}");
    assert!(
        pins.iter().all(|pin| *pin == TlaModel::TLA_RS_REV),
        "{pins:?}"
    );
}

/// The configuration of the machine fixture `name`.
fn machine_config(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/machine")
        .join(format!("{name}.cfg"))
}

#[test]
fn a_machine_is_a_model_of_one_node() {
    let case = || {
        let model = TlaModel::load_machine(&machine_config("Counter")).unwrap();
        assert_eq!(model.invariants(), ["TypeOK"]);
        let modules: Vec<&str> = model.module().sources().iter().map(|(m, _)| *m).collect();
        assert_eq!(
            modules,
            ["Counter"],
            "no file holds the module CounterMachine"
        );

        let oracle = Oracle::new(&model).unwrap();
        assert_eq!(oracle.variables(), ["node"]);
        let init = oracle.init_node(&Value::Int(7)).unwrap();
        assert_eq!(init.to_string(), "[n |-> 0]");
        let check = ModelCheck::run(&model, 1);
        assert_eq!((check.status(), check.distinct()), ("success", Some(5)));
        assert!(check.explores_init_and_next());

        let other = TlaModel::load(&machine_config("Counter"));
        assert!(matches!(other, Err(LoadError::SecondModel { .. })));
    };
    let _peak = in_own_process(module_path!(), "a_machine_is_a_model_of_one_node", case);
}

/// The message with which the machine fixture `name` does not load.
fn machine_refusal(name: &str) -> String {
    match TlaModel::load_machine(&machine_config(name)) {
        Err(LoadError::Load(message)) => message,
        Err(error) => panic!("{name}: {error}"),
        Ok(_) => panic!("{name} loaded"),
    }
}

#[test]
fn a_machine_that_states_a_behaviour_itself_is_refused() {
    let case = || {
        let named = machine_refusal("CounterNamed");
        assert!(named.starts_with("the configuration names INIT, NEXT or"));
        assert!(machine_refusal("CounterInit").contains("Init"));
        assert!(!machine_refusal("Absent").is_empty());
    };
    let name = "a_machine_that_states_a_behaviour_itself_is_refused";
    let _peak = in_own_process(module_path!(), name, case);
}
