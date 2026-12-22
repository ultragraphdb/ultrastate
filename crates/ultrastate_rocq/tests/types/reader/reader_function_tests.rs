// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::{cell_property, cell_refused};

#[test]
fn test_a_function_applied_is_its_body() {
    let added = r"FnApp == [i \in Server |-> i + nodes[i].term][2] = nodes[0].term";
    let expected =
        r"Definition FnApp (st : State) : Prop := 2 + term (nodes st 2) = term (nodes st 0).";
    assert_eq!(cell_property("function_applied", added, "FnApp"), expected);
}

#[test]
fn test_a_function_on_truth_values_is_refused() {
    let added = r"BoolFun == nodes[0].term = 1 /\ [b \in BOOLEAN |-> 1] = [b \in BOOLEAN |-> 2]";
    let what = cell_refused("function_booleans", added, "BoolFun", "BoolFun ==");
    assert_eq!(what, "a function on a set of something else than integers");
}

#[test]
fn test_functions_on_two_domains_are_not_compared() {
    let added = r"DomEq == [i \in 0..1 |-> nodes[0].term] = [i \in 0..5 |-> nodes[0].term]";
    let what = cell_refused("function_domains", added, "DomEq", "DomEq ==");
    let expected = "an equation of two types: Fun(Range(Int(0), Int(1)), Int) and Fun(Range(Int(0), Int(5)), Int)";
    assert_eq!(what, expected);
}

#[test]
fn test_a_definition_on_functions_is_read_at_each_domain() {
    let added = r"FunEq(f, g) == f = g
FE == FunEq(nodes[0].count, last) /\ FunEq([i \in 0..7 |-> last[0]], [i \in 0..7 |-> last[1]])";
    let expected = r"Definition FE (st : State) : Prop :=
  FunEq (count (nodes st 0)) (last st) = true /\ (forall x1, 0 <= x1 <= 7 -> last st 0 = last st 1).";
    assert_eq!(cell_property("function_two_domains", added, "FE"), expected);
}
