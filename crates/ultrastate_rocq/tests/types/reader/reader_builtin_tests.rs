// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, cell_property, definition};

/// `Cell.tla` with a second set of strings, of which one is a role.
fn live(name: &str, added: &str, property: &str) -> Case {
    Case::cell(name)
        .with(
            r#"Role == {"idle", "busy"}"#,
            "Role == {\"idle\", \"busy\"}\nLive == {\"busy\", \"gone\"}",
        )
        .adding(added)
        .property(property)
}

#[test]
fn test_a_role_in_another_set_of_strings_is_one_of_its_roles() {
    // `Live` holds the role `busy` alone: membership is equality with `Busy`, not `True`.
    let case = live(
        "builtin_in_live",
        r"InLive == nodes[0].role \in Live",
        "InLive",
    );
    let expected = r"Definition InLive (st : State) : Prop := role (nodes st 0) = Busy.";
    assert_eq!(definition(&case.spec(), "InLive"), expected);
}

#[test]
fn test_notin_is_the_negation_of_membership() {
    let added = r"NotIn == nodes[0].role \notin Live /\ nodes[0].term \notin {1, 2}";
    let case = live("builtin_not_in", added, "NotIn");
    let expected = r"Definition NotIn (st : State) : Prop :=
  role (nodes st 0) <> Busy /\ ~ (term (nodes st 0) = 1 \/ term (nodes st 0) = 2).";
    assert_eq!(definition(&case.spec(), "NotIn"), expected);
}

#[test]
fn test_an_intersection_with_another_set_of_strings() {
    let added = r"CapLive == \A x \in Server : nodes[x].role \in Role \cap Live";
    let case = live("builtin_cap_live", added, "CapLive");
    let expected = r"Definition CapLive (st : State) : Prop := forall x, Server x -> True /\ role (nodes st x) = Busy.";
    assert_eq!(definition(&case.spec(), "CapLive"), expected);
}

#[test]
fn test_a_string_of_no_role_is_refused() {
    let case = Case::cell("builtin_no_role")
        .adding(r#"Gone == nodes[0].role \in {"gone"}"#)
        .property("Gone");
    assert_eq!(case.refused_at("Gone =="), "a string that is not in Role");
}

#[test]
fn test_an_integer_in_a_set_of_truth_values_is_refused() {
    let case = Case::cell("builtin_int_bool")
        .adding(r"IntBool == nodes[0].term \in BOOLEAN")
        .property("IntBool");
    assert_eq!(
        case.refused_at("IntBool =="),
        "sets of elements of two types: Bool and Int"
    );
}

#[test]
fn test_subset_of_a_subset_field() {
    let added = r"SubEq == nodes[0].seen \subseteq nodes[1].seen";
    let expected = r"Definition SubEq (st : State) : Prop :=
  forall y, Server y -> seen (nodes st 0) y = true -> seen (nodes st 1) y = true.";
    assert_eq!(cell_property("builtin_subset", added, "SubEq"), expected);
}

#[test]
fn test_subset_of_a_union_with_values() {
    // `99` is outside `Server`: the union is no subset of a range, and each part is checked.
    let added = r"SubOut == nodes[0].seen \cup {99} \subseteq nodes[0].seen";
    let expected = r"Definition SubOut (st : State) : Prop :=
  (forall y, Server y -> seen (nodes st 0) y = true -> seen (nodes st 0) y = true) /\ seen (nodes st 0) 99 = true.";
    assert_eq!(
        cell_property("builtin_subset_union", added, "SubOut"),
        expected
    );
}

#[test]
fn test_subset_of_a_field_in_a_union_of_ranges() {
    let added = r"SubRange == nodes[0].seen \subseteq 0..1 \cup 2..2";
    let expected = r"Definition SubRange (st : State) : Prop :=
  forall y, Server y -> seen (nodes st 0) y = true -> 0 <= y <= 1 \/ 2 <= y <= 2.";
    assert_eq!(
        cell_property("builtin_subset_ranges", added, "SubRange"),
        expected
    );
}

#[test]
fn test_equality_of_subset_fields() {
    let added = r"SetEq == nodes[0].seen = nodes[1].seen \cap nodes[2].seen";
    let expected = r"Definition SetEq (st : State) : Prop :=
  (forall y, Server y -> seen (nodes st 0) y = true -> seen (nodes st 1) y = true /\ seen (nodes st 2) y = true) /\
  (forall y, Server y -> seen (nodes st 1) y = true -> seen (nodes st 2) y = true -> seen (nodes st 0) y = true).";
    assert_eq!(
        cell_property("builtin_set_equality", added, "SetEq"),
        expected
    );
}

#[test]
fn test_equality_of_records_that_hold_functions_compares_on_their_domains() {
    let added = r"SameNode == nodes[0] = InitNode(0) /\ nodes[1] # nodes[2]";
    let expected = r"Definition SameNode (st : State) : Prop := NodeEq (nodes st 0) (InitNode 0) /\ ~ NodeEq (nodes st 1) (nodes st 2).";
    assert_eq!(
        cell_property("builtin_node_equality", added, "SameNode"),
        expected
    );
}
