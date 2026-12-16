// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the index of `Message` refuses, and the largest `Message` it numbers.

use std::process::Output;

use crate::utils_tests::{fixture, run_gen, spec_scratch, stderr};

/// The output of `gen` on a node whose messages are `message` over the sets `sets`, in a state
/// with the further fields `fields`, each initially as `init` gives it.
fn generate(case: &str, (sets, message): (&str, &str), (fields, init): (&str, &str)) -> Output {
    let (spec, out) = spec_scratch(&format!("limit_{case}"), &fixture("nodes"));
    let module = format!(
        "---- MODULE Limit ----\nEXTENDS Integers, Sequences, BoundedSeq\n{sets}\n\
         Message == {message}\nNode == [me : 0..1{fields}]\nEvent == Message\n\
         NodeOut == [node : Node, out : BSeq(Message, 1)]\nInitNode(p) == [me |-> p{init}]\n\
         Step(s, e) == CASE e.tag = \"A\" -> [node |-> s, out |-> <<>>]\n====\n"
    );
    std::fs::write(spec.join("Limit.tla"), module).unwrap();
    std::fs::write(spec.join("Limit.cfg"), "").unwrap();
    run_gen(&[
        "--skip_obligations",
        "--folder_out_name=limit",
        spec.to_str().unwrap(),
        spec.join("Limit.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ])
}

/// Asserts that `gen` refuses the node of `sets` and `message` with `refusal`.
fn refuses(case: &str, sets: &str, message: &str, refusal: &str) {
    let output = generate(case, (sets, message), ("", ""));
    let printed = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{case}: {printed}");
    assert!(printed.contains(refusal), "{case}: {printed}");
}

/// A set of messages as a field of the state, initially empty.
const HISTORY: (&str, &str) = (", h : SUBSET Message", ", h |-> {}");

#[test]
fn numbers_a_union_of_2_to_the_20_values_and_refuses_one_more() {
    let sets = "V == 0..1023";
    let full = "[tag : {\"A\"}, a : V, b : V]";
    let more = "[tag : {\"A\"}, a : V, b : V] \\cup [tag : {\"B\"}]";
    for (case, state) in [("sent", ("", "")), ("held", HISTORY)] {
        let output = generate(&format!("full_{case}"), (sets, full), state);
        assert!(output.status.success(), "{case}: {}", stderr(&output));
        let refused = generate(&format!("more_{case}"), (sets, more), state);
        assert_eq!(refused.status.code(), Some(1), "{case}");
        assert!(
            stderr(&refused).contains(
                "Limit.tla:4:1: not translated: Message, a type of 1048577 values: an index \
                 numbers at most 2^20 (1048576)"
            ),
            "{case}: {}",
            stderr(&refused)
        );
    }
}

#[test]
fn refuses_a_union_of_any_size_naming_it_its_place_and_its_count() {
    let half = |tag: &str| format!("[tag : {{\"{tag}\"}}, a : SUBSET V]");
    let four = ["A", "B", "C", "D"].map(half).join(" \\cup ");
    for (case, sets, message, count) in [
        // Past `i64` in one variant, and in the sum of variants that each fit.
        ("i64", "V == 0..62", half("A"), "9223372036854775808"),
        ("sum", "V == 0..61", four, "18446744073709551616"),
        (
            "u128",
            "V == 0..63",
            "[tag : {\"A\"}, a : SUBSET V, b : SUBSET V]".to_owned(),
            "more than 2^127",
        ),
    ] {
        let refusal = format!(
            "Limit.tla:4:1: not translated: Message, a type of {count} values: an index numbers"
        );
        refuses(case, sets, &message, &refusal);
    }
}

#[test]
fn refuses_a_field_that_holds_a_union_or_a_set_of_other_than_integers() {
    let sets = "Id == 0..1\nNote == [tag : {\"X\"}, v : Id] \\cup [tag : {\"Y\"}]\n\
                Held == [x : Id, n : Note]";
    for (case, ty, what) in [
        ("union", "Note", "a tagged union"),
        (
            "tuples",
            "SUBSET (Id \\X Id)",
            "a set of other than integers",
        ),
        ("unions", "SUBSET Note", "a set of other than integers"),
        ("in_seq", "BSeq(Note, 1)", "a tagged union"),
        ("in_function", "[Id -> Note]", "a tagged union"),
        ("in_record", "Held", "a tagged union"),
    ] {
        let message = format!("[tag : {{\"A\"}}, to : Id, n : {ty}]");
        let refusal = format!(
            "Limit.tla:6:39: not translated: the field n of the variant \"A\" of Message, which \
             holds {what}"
        );
        refuses(case, sets, &message, &refusal);
    }
}

#[test]
fn refuses_sequences_of_two_types_that_print_as_one_name() {
    refuses(
        "seq_clash",
        "Bool == {\"x\", \"y\"}",
        "[tag : {\"A\"}, a : BSeq(Bool, 2), b : BSeq(BOOLEAN, 2)]",
        "not translated: the sequences of Bool (Limit.tla:4) and of bool, which both print as the \
         type BoolSeq2",
    );
}
