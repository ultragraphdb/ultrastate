// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, cell_decided, definition};

#[test]
fn test_a_property_with_a_subset_field_is_decided_over_the_members() {
    let added = r"SubEq == nodes[0].seen \subseteq nodes[1].seen";
    let expected = r"Definition SubEqX (sx : StateX) : bool := subsetb N (seen (nodesX sx 0)) (seen (nodesX sx 1)).";
    assert_eq!(cell_decided("decided_subset", added, "SubEq"), expected);
}

#[test]
fn test_a_property_over_a_union_with_values() {
    let added = r"Some == \E x \in nodes[0].seen \cup {0} : x = 0";
    let expected = r"Definition SomeX (sx : StateX) : bool :=
  existsb (fun x => seen (nodesX sx 0) x && (x =? 0)) (members N) || (0 =? 0).";
    assert_eq!(cell_decided("decided_union", added, "Some"), expected);
}

#[test]
fn test_a_definition_that_a_property_uses_is_decided_first() {
    let case = Case::cell("decided_used")
        .adding("Low(p) == nodes[p].term = 0\nAllLow == \\A p \\in Server : Low(p)")
        .property("AllLow");
    let exec = case.exec();
    let low = "Definition LowX (sx : StateX) (p : Z) : bool := term (nodesX sx p) =? 0.";
    assert_eq!(definition(&exec, "LowX"), low);
    let all =
        "Definition AllLowX (sx : StateX) : bool := forallb (fun p => LowX sx p) (members N).";
    assert_eq!(definition(&exec, "AllLowX"), all);
    let proof = "Proof. intros. unfold AllLow, AllLowX. cbn [nodes net grown last den]. decide_by ltac:(first [ apply Low_ok | equal ]). Qed.";
    assert!(exec.contains(proof), "{exec}");
}
