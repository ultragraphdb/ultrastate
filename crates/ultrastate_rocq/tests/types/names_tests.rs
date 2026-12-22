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
fn test_a_field_of_a_message_named_like_a_keyword_is_renamed() {
    let case = cell("names_field_keyword")
        .with("from : Server]", "end : Server]")
        .with("from |-> e.to]", "end |-> e.to]")
        .with("{e.from}]", "{e.end}]");
    let spec = case.spec();
    assert!(
        spec.contains("| Pong (to : Z) (end_value : Z).\n"),
        "{spec}"
    );
    assert!(
        spec.contains("| EvPong (to : Z) (end_value : Z).\n"),
        "{spec}"
    );
}

#[test]
fn test_a_field_of_a_message_named_like_a_type_is_renamed() {
    let case = cell("names_field_type")
        .with("from : Server]", "Z : Server]")
        .with("from |-> e.to]", "Z |-> e.to]")
        .with("{e.from}]", "{e.Z}]");
    assert!(case.spec().contains("| Pong (to : Z) (Z_value : Z).\n"));
}

#[test]
fn test_a_tag_named_like_a_command_is_renamed() {
    let case = cell("names_tag_command")
        .with(r#"{"Tick", "Stop"}"#, r#"{"Tick", "parameter"}"#)
        .with(r#"e.tag = "Stop""#, r#"e.tag = "parameter""#);
    let spec = case.spec();
    assert!(spec.contains("| Tick\n| Parameter_Event\n"), "{spec}");
    assert!(
        spec.contains("  | Parameter_Event => Quiet (InitNode (me s))\n"),
        "{spec}"
    );
}

#[test]
fn test_a_definition_named_like_a_bound_variable_is_renamed() {
    // The machine binds `q`: a definition of that name would be hidden in its updates.
    let case = cell("names_global_bound")
        .with("Nil == -1", "Nil == -1\nq == 2")
        .with(
            r"/\ last' = [last EXCEPT ![p] = r.node.term]",
            r"/\ last' = [last EXCEPT ![p] = q]",
        );
    let spec = case.spec();
    assert_eq!(definition(&spec, "q_def"), "Definition q_def : Z := 2.");
    assert!(
        spec.contains("  (forall q0, last st' q0 = (if q0 =? p then q_def else last st q0)).\n"),
        "{spec}"
    );
}

#[test]
fn test_a_definition_named_like_a_derived_name_is_renamed() {
    // `Node_eqb` is the equality of `Node`.
    let case = cell("names_derived")
        .with("Nil == -1", "Nil == -1\nNode_eqb == 3")
        .adding("Derived == nodes[0].term = Node_eqb")
        .property("Derived");
    let spec = case.spec();
    assert_eq!(
        definition(&spec, "Node_eqb_def"),
        "Definition Node_eqb_def : Z := 3."
    );
}
