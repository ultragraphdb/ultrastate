// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::{Case, cell_property, cell_refused, definition};

#[test]
fn test_a_definition_applied_to_itself_is_no_recursion() {
    let case = Case::cell("call_twice")
        .adding("F(x) == x + 1\nTwice == F(F(nodes[0].term)) = 2")
        .property("Twice");
    let spec = case.spec();
    assert_eq!(definition(&spec, "F"), "Definition F (x : Z) : Z := x + 1.");
    let expected = "Definition Twice (st : State) : Prop := F (F (term (nodes st 0))) = 2.";
    assert_eq!(definition(&spec, "Twice"), expected);
}

#[test]
fn test_a_recursive_definition_is_refused() {
    let added = "RECURSIVE Rec(_)\nRec(k) == IF k = 0 THEN 0 ELSE Rec(k - 1)\nRecP == Rec(nodes[0].term) = 0";
    let what = cell_refused("call_recursive", added, "RecP", "Rec(k) ==");
    assert_eq!(what, "a recursive definition");
}

#[test]
fn test_a_let_with_parameters_is_unfolded() {
    let added = r"LetPar == LET Twice2(x) == x + x IN Twice2(nodes[0].term) = Twice2(1)";
    let expected =
        r"Definition LetPar (st : State) : Prop := term (nodes st 0) + term (nodes st 0) = 1 + 1.";
    assert_eq!(
        cell_property("call_let_parameters", added, "LetPar"),
        expected
    );
}
