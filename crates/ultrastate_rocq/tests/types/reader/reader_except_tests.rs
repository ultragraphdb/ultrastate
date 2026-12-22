// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::cell_property;

#[test]
fn test_except_with_at_on_two_paths() {
    let added = r"ExA == [nodes[0] EXCEPT !.term = @ + 1, !.count[1] = @ * 2].count[1] = 4";
    let expected = r"Definition ExA (st : State) : Prop := upd (count (nodes st 0)) 1 (count (nodes st 0) 1 * 2) 1 = 4.";
    assert_eq!(cell_property("except_paths", added, "ExA"), expected);
}

#[test]
fn test_at_after_an_earlier_path_reads_the_updated_function() {
    let added = r"ExB == [last EXCEPT ![0] = 5, ![1] = @ + last[0]] = last";
    let expected = r"Definition ExB (st : State) : Prop :=
  forall x, Server x -> upd (upd (last st) 0 5) 1 (upd (last st) 0 5 1 + last st 0) x = last st x.";
    assert_eq!(cell_property("except_at", added, "ExB"), expected);
}

#[test]
fn test_except_through_a_function_and_a_field() {
    let added = r"ExC == [nodes[0].slots EXCEPT ![1].val = 3][1].val = 3";
    let expected = r"Definition ExC (st : State) : Prop :=
  val (upd (slots (nodes st 0)) 1 (mkSlot (some (slots (nodes st 0) 1)) 3) 1) = 3.";
    assert_eq!(cell_property("except_nested", added, "ExC"), expected);
}

#[test]
fn test_except_of_a_field_of_strings() {
    let added = r#"ExRole == [nodes[0] EXCEPT !.role = "busy"].role = "busy""#;
    let expected = r"Definition ExRole (st : State) : Prop := Busy = Busy.";
    assert_eq!(cell_property("except_role", added, "ExRole"), expected);
}
