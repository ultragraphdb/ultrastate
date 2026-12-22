// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
use crate::utils_tests::{cell_property, cell_refused};

#[test]
fn test_cardinality_of_a_field_and_of_a_filter() {
    let added = r"CardA == Cardinality(nodes[0].seen) > 1 /\ Cardinality({q \in Server : nodes[q].flag}) * 2 > N";
    let expected = r"Definition CardA (st : State) : Prop :=
  1 < card N (seen (nodes st 0)) /\ N < card N (fun x => ((0 <=? x) && (x <=? N - 1)) && flag (nodes st x)) * 2.";
    assert_eq!(
        cell_property("operator_cardinality", added, "CardA"),
        expected
    );
}

#[test]
fn test_cardinality_of_a_set_beyond_the_nodes_is_refused() {
    let added = r"CardB == Cardinality(nodes[0].seen \cup {99}) = 2";
    let what = cell_refused("operator_cardinality_out", added, "CardB", "CardB ==");
    assert_eq!(
        what,
        "the number of elements of a set that is no subset of 0..(k - 1)"
    );
}

#[test]
fn test_a_majority_written_as_a_cardinality() {
    let added = "IsMajority(S) == Cardinality(S) * 2 > N\nMaj == IsMajority(nodes[0].seen)";
    let expected = r"Definition Maj (st : State) : Prop := N < card N (seen (nodes st 0)) * 2.";
    assert_eq!(cell_property("operator_majority", added, "Maj"), expected);
}
