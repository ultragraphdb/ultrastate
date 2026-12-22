// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, cell_decided, cell_property, definition};

#[test]
fn test_two_variables_over_an_image_stay_apart() {
    // `p` and `q` each stand for `x + 1`; the second `x` must not capture the first.
    let case = Case::cell("quantifier_image")
        .adding(r"Apart == \A p, q \in {x + 1 : x \in Server} : p = q")
        .adding(r"Capture == nodes[0].term = 0 => Apart")
        .property("Capture");
    let expected = r"Definition Apart : bool := forallb (fun x => forallb (fun x0 => x + 1 =? x0 + 1) (members N)) (members N).";
    assert_eq!(definition(&case.spec(), "Apart"), expected);
}

#[test]
fn test_a_let_in_a_filter_is_bound_by_the_variable() {
    let added = r"FilterLet == \A p \in {x \in Server : LET y == x + nodes[x].term IN y * y = y} : nodes[p].term = 0";
    let expected = r"Definition FilterLet (st : State) : Prop :=
  forall p, Server p -> (let y := p + term (nodes st p) in y * y = y) -> term (nodes st p) = 0.";
    assert_eq!(
        cell_property("quantifier_filter_let", added, "FilterLet"),
        expected
    );
}

#[test]
fn test_a_let_over_values_is_bound_by_each() {
    let added = r"ValuesLet == \A x \in {1, 2} : LET y == x + nodes[0].term IN y * y = y";
    let expected = r"Definition ValuesLet (st : State) : Prop :=
  (let y := 1 + term (nodes st 0) in y * y = y) /\ (let y := 2 + term (nodes st 0) in y * y = y).";
    assert_eq!(
        cell_property("quantifier_values_let", added, "ValuesLet"),
        expected
    );
}

#[test]
fn test_a_let_over_an_image_is_bound_by_its_variable() {
    let added =
        r"ImageLet == \A x \in {z + 1 : z \in Server} : LET y == x + nodes[0].term IN y * y = y";
    let expected = r"Definition ImageLet (st : State) : Prop := forall z, Server z -> let y := z + 1 + term (nodes st 0) in y * y = y.";
    assert_eq!(
        cell_property("quantifier_image_let", added, "ImageLet"),
        expected
    );
}

#[test]
fn test_an_inner_range_bound_by_an_outer_variable() {
    let added = r"Inner == \A x \in Term : \A i \in 0..x : last[i] = nodes[i].term";
    let expected = r"Definition Inner (st : State) : Prop :=
  forall x, 0 <= x <= Max -> forall i, 0 <= i <= x -> last st i = term (nodes st i).";
    assert_eq!(
        cell_property("quantifier_inner_range", added, "Inner"),
        expected
    );
    let decided = r"Definition InnerX (sx : StateX) : bool :=
  forallb (fun x => forallb (fun i => lastX sx i =? term (nodesX sx i)) (zr 0 x)) (zr 0 Max).";
    assert_eq!(
        cell_decided("quantifier_inner_range_x", added, "Inner"),
        decided
    );
}

#[test]
fn test_a_function_set_inside_a_quantifier_keeps_its_bound() {
    // The variable of `[Server -> 0..x]` must not be named `x`.
    let added = r"FunBound == \A x \in Term : nodes[0].count \in [Server -> 0..x]";
    let expected = r"Definition FunBound (st : State) : Prop :=
  forall x, 0 <= x <= Max -> forall x0, Server x0 -> 0 <= count (nodes st 0) x0 <= x.";
    assert_eq!(
        cell_property("quantifier_function_set", added, "FunBound"),
        expected
    );
}

#[test]
fn test_a_union_is_two_quantifiers() {
    let added = r"Union == \A x \in 0..1 \cup 3..4 : nodes[x].term = 0";
    let expected = r"Definition Union (st : State) : Prop :=
  (forall x, 0 <= x <= 1 -> term (nodes st x) = 0) /\ (forall x, 3 <= x <= 4 -> term (nodes st x) = 0).";
    assert_eq!(cell_property("quantifier_union", added, "Union"), expected);
    let added_2 = r"Some == \E x \in nodes[0].seen \cup {0} : x = 0";
    let expected_2 = r"Definition Some (st : State) : Prop := (exists x, Server x /\ seen (nodes st 0) x = true /\ x = 0) \/ 0 = 0.";
    assert_eq!(
        cell_property("quantifier_union_exists", added_2, "Some"),
        expected_2
    );
}

#[test]
fn test_a_subset_field_is_quantified_over_its_base() {
    let added = r"Seen == \A x \in nodes[0].seen : nodes[x].term = 0";
    let expected = r"Definition Seen (st : State) : Prop := forall x, Server x -> seen (nodes st 0) x = true -> term (nodes st x) = 0.";
    assert_eq!(cell_property("quantifier_seen", added, "Seen"), expected);
}

#[test]
fn test_a_difference_is_a_condition() {
    let added = r"Minus == \A x \in Server \ {0} : nodes[x].term = 0";
    let expected = r"Definition Minus (st : State) : Prop := forall x, Server x -> x <> 0 -> term (nodes st x) = 0.";
    assert_eq!(cell_property("quantifier_minus", added, "Minus"), expected);
}

#[test]
fn test_an_empty_range_is_kept() {
    let added = r"Empty == \A x \in 1..0 : nodes[x].term = 7";
    let expected =
        r"Definition Empty (st : State) : Prop := forall x, 1 <= x <= 0 -> term (nodes st x) = 7.";
    assert_eq!(cell_property("quantifier_empty", added, "Empty"), expected);
}

#[test]
fn test_subsets_are_functions() {
    let added = r"Sub == \E s \in SUBSET Server : nodes[0].seen = s";
    let expected = r"Definition Sub (st : State) : Prop :=
  exists s,
    SubsetOf (members N) s /\
    (forall y, Server y -> seen (nodes st 0) y = true -> s y = true) /\
    (forall y, Server y -> s y = true -> seen (nodes st 0) y = true).";
    assert_eq!(cell_property("quantifier_subsets", added, "Sub"), expected);
}

#[test]
fn test_a_variable_named_like_a_name_of_the_text_is_renamed() {
    let added = r"Shadow == \A st \in Server : \A fun \in Server : \E match \in Server : nodes[st].term = fun + match";
    let expected = r"Definition Shadow (st : State) : Prop :=
  forall st0,
    Server st0 ->
    forall fun0, Server fun0 -> exists match0, Server match0 /\ term (nodes st st0) = fun0 + match0.";
    assert_eq!(
        cell_property("quantifier_shadow", added, "Shadow"),
        expected
    );
}

#[test]
fn test_nested_existence() {
    let added =
        r"Pair == \E p \in Server : \E q \in Server : p # q /\ nodes[p].term = nodes[q].term";
    let expected = r"Definition Pair (st : State) : Prop :=
  exists p, Server p /\ (exists q, Server q /\ p <> q /\ term (nodes st p) = term (nodes st q)).";
    assert_eq!(cell_property("quantifier_nested", added, "Pair"), expected);
}

#[test]
fn test_choose_is_the_first_of_a_range() {
    let added = r"Chosen == (CHOOSE x \in 0..Max : x >= nodes[0].term) = nodes[0].term";
    let expected = r"Definition Chosen (st : State) : Prop := choose (zr 0 Max) (fun x => term (nodes st 0) <=? x) = term (nodes st 0).";
    assert_eq!(
        cell_property("quantifier_choose", added, "Chosen"),
        expected
    );
}
