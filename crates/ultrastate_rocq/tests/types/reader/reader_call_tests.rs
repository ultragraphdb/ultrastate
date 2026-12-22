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

/// `Cell.tla` with a node field of the bounded sequences that `body` defines.
fn bounded(name: &str, body: &str) -> Case {
    Case::cell(name)
        .with(
            "EXTENDS Integers, FiniteSets",
            "EXTENDS Integers, FiniteSets, Sequences",
        )
        .with("Nil == -1", &format!("Nil == -1\nBSeq(S, n) == {body}"))
        .with(
            "slots : [Server -> Slot]]",
            "slots : [Server -> Slot], log : BSeq(Term, 2)]",
        )
        .with(
            r"slots |-> [x \in Server |-> None]]",
            r"slots |-> [x \in Server |-> None], log |-> <<>>]",
        )
        .adding("Zero == nodes[0].term = 0")
        .property("Zero")
}

#[test]
fn test_a_bounded_sequence_is_a_list_with_a_domain() {
    let (spec, exec) = bounded("call_bseq", r"UNION {[1..k -> S] : k \in 0..n}").texts();
    assert!(spec.contains("log : list Z"), "{spec}");
    let domain = "(len (log a) <= 2 /\\ (forall x, In x (log a) -> 0 <= x <= Max))";
    assert!(spec.contains(domain), "{spec}");
    assert!(exec.contains("list_eqb Z.eqb (log a) (log b)"), "{exec}");
}

#[test]
fn test_another_bseq_is_refused() {
    let case = bounded("call_bseq_other", r"UNION {[1..k -> S] : k \in 1..n}");
    assert_eq!(
        case.refused_at("log : BSeq"),
        "a BSeq other than BoundedSeq's"
    );
}

#[test]
fn test_an_operator_that_takes_an_operator_is_refused() {
    let added = "Apply(F(_), x) == F(x)\nInc(x) == x + 1\nApplied == Apply(Inc, nodes[0].term) = 1";
    let what = cell_refused("call_operator_argument", added, "Applied", "Applied ==");
    assert_eq!(what, "an operator that takes an operator");
}
