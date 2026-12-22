// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::Case;

/// `Cell.tla` with Sequences and the property `Sq` that `added` defines.
pub(super) fn sequences(name: &str, added: &str) -> Case {
    Case::cell(name)
        .with(
            "EXTENDS Integers, FiniteSets",
            "EXTENDS Integers, FiniteSets, Sequences",
        )
        .adding(added)
        .property("Sq")
}

#[test]
fn test_the_length_an_element_and_the_emptiness_of_a_sequence() {
    let case = sequences(
        "program_sequence_parts",
        r"Sq == Len(<<nodes[0].term>>) = 1 /\ (<<nodes[0].term>> \o <<2>>)[2] = 2 /\ <<nodes[0].flag>> # <<>>",
    );
    let spec = case.spec();
    let expected = "Definition Sq (st : State) : Prop :=\n  len [term (nodes st 0)] = 1 /\\ elt 0 ([term (nodes st 0)] ++ [2]) 2 = 2 /\\ [flag (nodes st 0)] <> [].";
    assert_eq!(crate::utils_tests::definition(&spec, "Sq"), expected);
    let executable = "Definition SqX (sx : StateX) : bool :=\n  (len [term (nodesX sx 0)] =? 1) &&\n  ((elt 0 ([term (nodesX sx 0)] ++ [2]) 2 =? 2) && negb (list_eqb Bool.eqb [flag (nodesX sx 0)] [])).";
    assert_eq!(
        crate::utils_tests::definition(&case.exec(), "SqX"),
        executable
    );
}

#[test]
fn test_an_element_outside_a_sequence_of_records_and_tuples_is_a_default_value() {
    let case = sequences(
        "program_sequence_defaults",
        r#"Sq == <<nodes[0].slots[0]>>[1].val = 0 /\ <<<<nodes[0].term, 1>>>>[1][2] = 1 /\ <<nodes[0].role>>[1] = "idle""#,
    );
    let expected = "Definition Sq (st : State) : Prop :=\n  val (elt (mkSlot false 0) [slots (nodes st 0) 0] 1) = 0 /\\\n  snd (elt (0, 0) [(term (nodes st 0), 1)] 1) = 1 /\\\n  elt Idle [role (nodes st 0)] 1 = Idle.";
    assert_eq!(crate::utils_tests::definition(&case.spec(), "Sq"), expected);
}

#[test]
fn test_an_element_of_a_type_without_a_default_value_is_refused() {
    let case = sequences(
        "program_sequence_no_default",
        r"Sq == <<nodes[0]>>[1].term = 0",
    );
    let expected = "an element of a sequence of a type without a default value";
    assert_eq!(case.refused_at("Sq =="), expected);
}
