// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, cell_refused};

const PROPERTY: &str = "Zero == nodes[0].term = 0";

fn cell(name: &str) -> Case {
    Case::cell(name).adding(PROPERTY).property("Zero")
}

#[test]
fn test_a_message_without_its_address_is_refused() {
    let case = cell("read_address")
        .with(
            r#"\cup [tag : {"Pong"}, to : Server, from : Server]"#,
            r#"\cup [tag : {"Pong"}, dest : Server, from : Server]"#,
        )
        .with(
            r#"[tag |-> "Pong", to |-> s.me, from |-> e.to]"#,
            r#"[tag |-> "Pong", dest |-> s.me, from |-> e.to]"#,
        );
    let what = case.refused_at("Message ==");
    assert_eq!(
        what,
        "the message Pong, whose field to is missing or holds no integer"
    );
}

#[test]
fn test_nodes_on_another_set_than_their_identities_are_refused() {
    let case = cell("read_nodes_domain").with(
        r"/\ nodes \in [Server -> Node]",
        r"/\ nodes \in [Term -> Node]",
    );
    let what = case.refused_at("TypeOK ==");
    let expected =
        "a TypeOK whose nodes are no [Nodes -> Node] or whose network is no set of Message";
    assert_eq!(what, expected);
}

#[test]
fn test_identities_other_than_from_zero_are_refused() {
    let case = cell("read_identities").with("Server == 0..(N - 1)", "Server == 1..N");
    let what = case.refused_at("Server ==");
    assert_eq!(what, "nodes whose identities are no 0..(k - 1)");
}

#[test]
fn test_a_step_without_node_and_out_is_refused() {
    let case = cell("read_step").with(
        "Quiet(s) == [node |-> s, out |-> <<>>]",
        "Quiet(s) == [node |-> s, out |-> <<>>, extra |-> 1]",
    );
    let what = case.refused_at("Quiet(s) ==");
    assert_eq!(what, "a record of no record type that a definition names");
}

#[test]
fn test_a_third_union_of_tagged_records_is_refused() {
    let case = cell("read_third_union")
        .with(
            r#"Role == {"idle", "busy"}"#,
            "Role == {\"idle\", \"busy\"}\nCmd == [tag : {\"go\"}, x : Server] \\cup [tag : {\"halt\"}]",
        )
        .adding("Third == nodes[0].term = 0 /\\ Cmd = Cmd")
        .property("Third");
    let what = case.refused_at("Cmd ==");
    let expected = "a union of records told apart by tag beside Message and the local events";
    assert_eq!(what, expected);
}

#[test]
fn test_a_property_that_is_no_truth_value_of_the_state_is_refused() {
    let what = cell_refused(
        "read_constant",
        "Constant == N = 3",
        "Constant",
        "Constant ==",
    );
    assert_eq!(
        what,
        "the property Constant, which is no truth value of the state"
    );
    let what_2 = cell_refused(
        "read_integer",
        "Integer == nodes[0].term",
        "Integer",
        "Integer ==",
    );
    assert_eq!(
        what_2,
        "the property Integer, which is no truth value of the state"
    );
}

#[test]
fn test_a_property_that_no_proof_decides_is_refused() {
    let added = r"Pings == nodes[0].term = 0 /\ \A m \in net : m.to = 0";
    let what = cell_refused("read_messages", added, "Pings", "Pings ==");
    assert_eq!(
        what,
        "the property Pings, which holds a quantifier over messages or tuples"
    );
    let added_2 = "Pings2 == \\E m \\in net : m.to = 0 /\\ nodes[0].term = 0\nUses == Pings2";
    let what_2 = cell_refused("read_messages_used", added_2, "Uses", "Uses ==");
    assert_eq!(
        what_2,
        "the property Uses, which holds a quantifier over messages or tuples"
    );
    let added_3 = r"Roles == \A r \in Role : nodes[0].role = r";
    let what_3 = cell_refused("read_strings", added_3, "Roles", "Roles ==");
    let expected =
        "the property Roles, which holds a quantifier over the strings of a set or over BOOLEAN";
    assert_eq!(what_3, expected);
    let added_4 = r"Flags == \E b \in BOOLEAN : nodes[0].flag = b";
    let what_4 = cell_refused("read_booleans", added_4, "Flags", "Flags ==");
    let expected_2 =
        "the property Flags, which holds a quantifier over the strings of a set or over BOOLEAN";
    assert_eq!(what_4, expected_2);
}

#[test]
fn test_an_unknown_property_is_refused() {
    let error = Case::cell("read_unknown").property("Missing").refusal();
    assert_eq!(error.what(), "no definition Missing");
    assert!(error.location().is_none());
}

#[test]
fn test_a_specification_of_one_machine_is_refused() {
    let case = Case::of("read_machine", "Counter")
        .config("CONSTANTS\n  Max = 3\n")
        .property("Holds");
    let what = case.refused_at("Next ==");
    assert!(
        what.starts_with("not a TLA-core cluster: Next, other than"),
        "{what}"
    );
}

#[test]
fn test_a_missing_module_is_refused() {
    let error = Case::cell("read_no_module")
        .proof("module Absent\ninvariant Holds\nproperty Holds\nconfiguration Case.cfg\n")
        .refusal();
    assert!(error.location().is_none());
    assert!(error.what().contains("Absent.tla"), "{error}");
}

#[test]
fn test_a_module_of_the_folder_spec_is_read() {
    // `INSTANCE` reads a module of `spec/`; its operators are translated with the
    // substitutions made.
    let case = Case::cell("read_instance")
        .beside("Ops")
        .with("Nil == -1", "Nil == -1\nO == INSTANCE Ops WITH Base <- 5")
        .adding("Shifted == O!Shift(nodes[0].term) = 7")
        .property("Shifted");
    let spec = case.spec();
    assert!(
        spec.contains("Definition Shifted (st : State) : Prop := Shift (term (nodes st 0)) = 7.\n"),
        "{spec}"
    );
    assert!(
        spec.contains("Definition Shift (x : Z) : Z := x + 5.\n"),
        "{spec}"
    );
}
