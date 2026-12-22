// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Case;

const SEQUENCES: &str =
    "Len, an element, or the emptiness of a sequence, which the library has no Sequences.v for";

fn sequences(name: &str, added: &str) -> Case {
    Case::cell(name)
        .with(
            "EXTENDS Integers, FiniteSets",
            "EXTENDS Integers, FiniteSets, Sequences",
        )
        .adding(added)
        .property("Sq")
}

#[test]
fn test_the_emptiness_of_a_sequence_is_refused_at_its_definition() {
    let case = sequences(
        "program_empty_sequence",
        r"Sq == nodes[0].term = 0 /\ <<nodes[0].term>> # <<>>",
    );
    assert_eq!(case.refused_at("Sq =="), SEQUENCES);
}

#[test]
fn test_concatenation_and_a_sequence_of_a_range() {
    let case = sequences(
        "program_sequence_of",
        r"Sq == nodes[0].term = 0 /\ <<1>> \o <<2>> = <<1, 2>> /\ [i \in 1..2 |-> i * nodes[0].term] = <<0, 0>>",
    );
    let expected = "Definition Sq (st : State) : Prop :=\n  term (nodes st 0) = 0 /\\ [1] ++ [2] = [1; 2] /\\ map (fun i => i * term (nodes st 0)) (zr 1 2) = [0; 0].";
    assert_eq!(crate::utils_tests::definition(&case.spec(), "Sq"), expected);
}
