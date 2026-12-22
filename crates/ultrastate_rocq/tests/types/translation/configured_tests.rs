// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, definition};

fn cell(name: &str) -> Case {
    Case::cell(name)
        .adding("Zero == nodes[0].term = 0")
        .property("Zero")
}

#[test]
fn test_a_constant_that_is_no_number_is_refused() {
    let case =
        cell("configured_string").config("CONSTANTS\n  N = 3\n  Max = \"two\"\n  Buggy = FALSE\n");
    let error = case.refusal();
    assert!(error.location().is_none());
    assert!(
        error
            .what()
            .ends_with("Case.cfg: the constant Max, which is neither a number nor a truth value"),
        "{error}"
    );
}

#[test]
fn test_a_replacement_of_no_definition_is_refused() {
    let case = cell("configured_no_definition")
        .config("CONSTANTS\n  N = 3\n  Max = 2\n  Buggy = FALSE\n  Nil <- Absent\n");
    let error = case.refusal();
    assert!(
        error
            .what()
            .ends_with("Case.cfg: Nil <- Absent, where one of them is no definition"),
        "{error}"
    );
}

#[test]
fn test_a_replaced_definition_is_its_replacement() {
    let case = Case::cell("configured_replaced")
        .with("Nil == -1", "Nil == -1\nMCNil == -2")
        .config("CONSTANTS\n  N = 3\n  Max = 2\n  Buggy = FALSE\n  Nil <- MCNil\n")
        .adding("Zero == nodes[0].lead = Nil")
        .property("Zero");
    let spec = case.spec();
    assert_eq!(
        definition(&spec, "Zero"),
        "Definition Zero (st : State) : Prop := lead (nodes st 0) = MCNil."
    );
}

#[test]
fn test_a_constant_replaced_by_a_definition_is_refused() {
    let case = Case::cell("configured_constant")
        .with("Nil == -1", "Nil == -1\nThree == 3")
        .config("CONSTANTS\n  N <- Three\n  Max = 2\n  Buggy = FALSE\n")
        .adding("Zero == nodes[0].term = 0")
        .property("Zero");
    let error = case.refusal();
    assert!(
        error
            .what()
            .ends_with("Case.cfg: N <- Three, where one of them is no definition"),
        "{error}"
    );
}

#[test]
fn test_two_configurations_of_other_types_are_refused() {
    let case = cell("configured_two")
        .proof("module Cell\ninvariant Holds\nproperty Zero\nconfiguration Case.cfg\nconfiguration Other.cfg\n");
    let folder = case.folder();
    std::fs::write(
        folder.join("Other.cfg"),
        "CONSTANTS\n  N = 3\n  Max = TRUE\n  Buggy = FALSE\n",
    )
    .unwrap();
    let error = ultrastate_rocq::Translation::read(&folder).unwrap_err();
    assert_eq!(
        error.what(),
        "Other.cfg, which gives constants of other types than the configuration before"
    );
}
