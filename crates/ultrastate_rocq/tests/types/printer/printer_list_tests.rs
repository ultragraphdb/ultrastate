// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, definition};

#[test]
fn test_a_definition_without_the_state_lists_each_kind_of_set() {
    let case = Case::cell("list_kinds")
        .adding(
            r"Pure == /\ \A x \in 0..2 : x >= 0
        /\ \A b \in BOOLEAN : b \/ ~b
        /\ \A r \in Role : r = r
        /\ \E s \in SUBSET (0..2) : 1 \in s
        /\ \A x \in {y * 2 : y \in 1..2} : x > 0
        /\ (CHOOSE x \in 0..3 : x > 2) = 3
PureP == nodes[0].term = 0 /\ Pure",
        )
        .property("PureP");
    let expected = r"Definition Pure : bool :=
  forallb (fun x => 0 <=? x) (zr 0 2) &&
  forallb (fun b => b || negb b) bools &&
  forallb (fun r => Role_eqb r r) [Idle; Busy] &&
  existsb (fun s => mem s 1) (subsets (zr 0 2)) &&
  forallb (fun y => 0 <? y * 2) (zr 1 2) &&
  (choose (zr 0 3) (fun x1 => 2 <? x1) =? 3).";
    assert_eq!(definition(&case.spec(), "Pure"), expected);
}
