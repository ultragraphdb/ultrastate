// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, cell_decided, cell_property, cell_refused};

#[test]
fn test_arithmetic_keeps_its_grouping() {
    let added = r"Arith == nodes[0].term = (1 - 2) - 3 /\ last[0] = 1 - (2 - 3)
          /\ last[1] = 2 * (3 + 4) /\ last[2] = -(1 + nodes[0].term)";
    let expected = r"Definition Arith (st : State) : Prop :=
  term (nodes st 0) = 1 - 2 - 3 /\
  last st 0 = 1 - (2 - 3) /\
  last st 1 = 2 * (3 + 4) /\
  last st 2 = - (1 + term (nodes st 0)).";
    assert_eq!(cell_property("expr_arith", added, "Arith"), expected);
}

#[test]
fn test_negation_binds_as_in_tla() {
    // `-a \div 2` is `-(a \div 2)`, and `-a % 2` is `(-a) % 2`: `\div` binds closer than the
    // prefix minus, `%` less close. Rocq's `-` binds closer than `/` and `mod`.
    let added = r"Neg == -nodes[0].term \div 2 = -nodes[0].term % 2
          /\ 1 - -2 = last[0] /\ 2 * -3 = last[1] /\ - - last[2] = 1";
    let expected = r"Definition Neg (st : State) : Prop :=
  - (term (nodes st 0) / 2) = - (term (nodes st 0)) mod 2 /\
  1 - -2 = last st 0 /\
  2 * -3 = last st 1 /\
  - (- (last st 2)) = 1.";
    assert_eq!(cell_property("expr_negation", added, "Neg"), expected);
}

#[test]
fn test_division_and_modulo_of_literals() {
    let added = r"DivMod == nodes[0].term \div 2 = -7 \div 2 /\ nodes[0].term % 3 = -7 % 3";
    let expected = r"Definition DivMod (st : State) : Prop := term (nodes st 0) / 2 = - (7 / 2) /\ term (nodes st 0) mod 3 = -7 mod 3.";
    assert_eq!(cell_property("expr_div_mod", added, "DivMod"), expected);
}

#[test]
fn test_comparisons_keep_their_operands_in_order() {
    let added = r"Compare == nodes[0].term < 1 /\ nodes[0].term <= 1 /\ nodes[0].term > 1
          /\ nodes[0].term >= 1 /\ nodes[0].term # 1";
    let expected = r"Definition Compare (st : State) : Prop :=
  term (nodes st 0) < 1 /\
  term (nodes st 0) <= 1 /\
  1 < term (nodes st 0) /\
  1 <= term (nodes st 0) /\
  term (nodes st 0) <> 1.";
    assert_eq!(cell_property("expr_compare", added, "Compare"), expected);
    let decided = r"Definition CompareX (sx : StateX) : bool :=
  (term (nodesX sx 0) <? 1) &&
  ((term (nodesX sx 0) <=? 1) &&
    ((1 <? term (nodesX sx 0)) && ((1 <=? term (nodesX sx 0)) && negb (term (nodesX sx 0) =? 1)))).";
    assert_eq!(cell_decided("expr_compare_x", added, "Compare"), decided);
}

#[test]
fn test_connectives_keep_their_parentheses() {
    let added = r"Logic == (nodes[0].flag => nodes[1].flag) /\ (nodes[0].flag <=> nodes[2].flag)
          /\ ~(nodes[0].flag \/ nodes[1].flag)";
    let expected = r"Definition Logic (st : State) : Prop :=
  (flag (nodes st 0) = true -> flag (nodes st 1) = true) /\
  flag (nodes st 0) = flag (nodes st 2) /\
  ~ (flag (nodes st 0) = true \/ flag (nodes st 1) = true).";
    assert_eq!(cell_property("expr_logic", added, "Logic"), expected);
}

#[test]
fn test_implication_inside_a_conjunction() {
    let added =
        r"ImplIn == \A p \in Server : (nodes[p].flag => nodes[p].term = 0) /\ nodes[p].term >= 0";
    let expected = r"Definition ImplIn (st : State) : Prop :=
  forall p, Server p -> (flag (nodes st p) = true -> term (nodes st p) = 0) /\ 0 <= term (nodes st p).";
    assert_eq!(cell_property("expr_implication", added, "ImplIn"), expected);
}

#[test]
fn test_if_as_an_operand() {
    let added = r"IfTerm == (IF nodes[0].flag THEN 1 ELSE 2) + 1 = last[0]";
    let expected = r"Definition IfTerm (st : State) : Prop := (if flag (nodes st 0) then 1 else 2) + 1 = last st 0.";
    assert_eq!(cell_property("expr_if", added, "IfTerm"), expected);
}

#[test]
fn test_truth_values_compared() {
    let added = r"BoolEq == nodes[0].flag = (nodes[1].term = 0) /\ (nodes[0].term < 1) = (nodes[1].term < 1)
          /\ ~(nodes[0].term = 1) /\ ~nodes[0].flag";
    let expected = r"Definition BoolEq (st : State) : Prop :=
  flag (nodes st 0) = (term (nodes st 1) =? 0) /\
  (term (nodes st 0) <? 1) = (term (nodes st 1) <? 1) /\
  term (nodes st 0) <> 1 /\
  flag (nodes st 0) = false.";
    assert_eq!(cell_property("expr_bool_eq", added, "BoolEq"), expected);
}

#[test]
fn test_conjunction_stops_at_a_test_of_the_tag() {
    // `e.term` exists for `Ping` alone: in the arm of `Stop` the conjunction is false before it.
    let case = Case::cell("expr_tag_and")
        .with(
            r#"[] e.tag = "Stop" -> Quiet(InitNode(s.me))"#,
            r#"[] e.tag = "Stop" -> IF e.tag = "Ping" /\ e.term = 1 THEN Quiet(s) ELSE Quiet(InitNode(s.me))"#,
        )
        .adding(r"P == nodes[0].term = 0")
        .property("P");
    assert!(
        case.spec()
            .contains("\n  | Stop => Quiet (InitNode (me s))\n")
    );
}

#[test]
fn test_disjunction_stops_at_a_true_test_of_the_tag() {
    let case = Case::cell("expr_tag_or")
        .with(
            r#"[] e.tag = "Stop" -> Quiet(InitNode(s.me))"#,
            r#"[] e.tag = "Stop" -> IF e.tag = "Stop" \/ e.term = 1 THEN Quiet(s) ELSE Quiet(InitNode(s.me))"#,
        )
        .adding(r"P == nodes[0].term = 0")
        .property("P");
    assert!(case.spec().contains("\n  | Stop => Quiet s\n"));
}

#[test]
fn test_an_operator_without_a_rule_is_refused() {
    let added = r"Pow == nodes[0].term ^ 2 = 4";
    let what = cell_refused("expr_power", added, "Pow", "Pow ==");
    assert_eq!(what, "the operator ^");
}
