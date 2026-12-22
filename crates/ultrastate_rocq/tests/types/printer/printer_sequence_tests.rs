// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::{Case, definition};

/// `Cell.tla` with the definitions `added`, among them the property `Sq`.
fn sequences(name: &str, added: &str) -> Case {
    Case::cell(name)
        .with(
            "EXTENDS Integers, FiniteSets",
            "EXTENDS Integers, FiniteSets, Sequences",
        )
        .adding(added)
        .property("Sq")
}

const IMPORT: &str = "From UltraState Require Import Ranges Majority Update Finite Cluster";

#[test]
fn test_length_element_and_emptiness_of_a_sequence() {
    let case = sequences(
        "sequence_operators",
        r"Two == <<nodes[0].term>> \o <<1>>
Sq == Len(Two) = 2 /\ Two[1] = nodes[0].term /\ Two # <<>> /\ <<>> = Two",
    );
    let (spec, exec) = case.texts();
    let expected = r"Definition Sq (st : State) : Prop :=
  len (Two st) = 2 /\ elt 0 (Two st) 1 = term (nodes st 0) /\ Two st <> [] /\ [] = Two st.";
    assert_eq!(definition(&spec, "Sq"), expected);
    let decided = r"Definition SqX (sx : StateX) : bool :=
  (len (TwoX sx) =? 2) && ((elt 0 (TwoX sx) 1 =? term (nodesX sx 0)) && (negb (nilb (TwoX sx)) && nilb (TwoX sx))).";
    assert_eq!(definition(&exec, "SqX"), decided);
    assert!(exec.contains("decide_by ltac:(first [ apply d_nil | apply d_nil_left | equal ])"));
    for text in [spec, exec] {
        assert!(text.contains(&format!("{IMPORT} Sequences.\n")));
    }
}

#[test]
fn test_a_specification_without_sequences_does_not_import_them() {
    let case = sequences("sequence_none", "Sq == nodes[0].term = 0");
    let (spec, exec) = case.texts();
    for text in [spec, exec] {
        assert!(text.contains(&format!("{IMPORT}.\n")));
    }
}

/// The value that stands in for `sequence[7]`.
fn beyond(name: &str, sequence: &str, rest: &str) -> String {
    let added = format!("Sq == nodes[0].term = 0 /\\ {sequence}[7]{rest}");
    let text = definition(&sequences(name, &added).spec(), "Sq");
    let (_, after) = text.split_once("elt ").expect("an element");
    let (value, _) = after.split_once(" [").expect("a sequence");
    value.to_owned()
}

#[test]
fn test_an_element_beyond_the_ends_is_a_value_of_the_type() {
    let of = |name: &str, sequence: &str, rest: &str| beyond(name, sequence, rest);
    assert_eq!(of("sequence_bool", "<<TRUE>>", ""), "false");
    assert_eq!(
        of("sequence_enum", "<<nodes[0].role>>", " = nodes[1].role"),
        "Idle"
    );
    assert_eq!(
        of("sequence_record", "<<nodes[0].slots[0]>>", ".val = 0"),
        "(mkSlot false 0)"
    );
    assert_eq!(
        of("sequence_function", "<<last>>", "[0] = 0"),
        "(fun _ => 0)"
    );
    assert_eq!(
        of("sequence_subset", "<<nodes[0].seen>>", " = {}"),
        "(fun _ => false)"
    );
    assert_eq!(
        of("sequence_tuple", "<< <<1, TRUE>> >>", "[1] = 0"),
        "(0, false)"
    );
    let ping = r#"[tag |-> "Ping", to |-> 0, term |-> 1]"#;
    assert_eq!(
        of(
            "sequence_message",
            &format!("<<{ping}>>"),
            &format!(" = {ping}")
        ),
        "(Ping 0 0)"
    );
    assert_eq!(of("sequence_nested", "<< <<1>> >>", " = <<2>>"), "[]");
}

#[test]
fn test_an_element_of_a_sequence_of_strings_is_refused() {
    let case = sequences(
        "sequence_strings",
        r#"Sq == nodes[0].term = 0 /\ <<"a">>[1] = "a""#,
    );
    assert_eq!(
        case.refused_at("Sq =="),
        "an element of the type Str of a sequence"
    );
}
