// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What the index of `Message` refuses where a state holds a set of messages, what a node that
//! holds none leaves out instead, and the largest `Message` an index numbers.

use std::process::Output;

use crate::utils_tests::{fixture, run_gen, rustc_lib, scratch, spec_scratch, stderr};

/// The output of `gen` on a node whose messages are `message` over the sets `sets`, in a state
/// with the further fields `fields`, each initially as `init` gives it.
fn generate(case: &str, (sets, message): (&str, &str), (fields, init): (&str, &str)) -> Output {
    let (spec, out) = spec_scratch(&format!("limit_{case}"), &fixture("nodes"));
    let arms: Vec<String> = ["A", "B", "C", "D"]
        .iter()
        .filter(|tag| message.contains(&format!("[tag : {{\"{tag}\"}}")))
        .map(|tag| format!("e.tag = \"{tag}\" -> [node |-> s, out |-> <<>>]"))
        .collect();
    let arms = arms.join(" [] ");
    let module = format!(
        "---- MODULE Limit ----\nEXTENDS Integers, Sequences, BoundedSeq\n{sets}\n\
         Message == {message}\nNode == [me : 0..1{fields}]\nEvent == Message\n\
         NodeOut == [node : Node, out : BSeq(Message, 1)]\nInitNode(p) == [me |-> p{init}]\n\
         Step(s, e) == CASE {arms}\n====\n"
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

/// Asserts that `gen` refuses the node of `sets` and `message`, whose state has the further
/// fields `state`, with `refusal`.
fn refuses(case: &str, (sets, message): (&str, &str), state: (&str, &str), refusal: &str) {
    let output = generate(case, (sets, message), state);
    let printed = stderr(&output);
    assert_eq!(output.status.code(), Some(1), "{case}: {printed}");
    assert!(printed.contains(refusal), "{case}: {printed}");
}

/// The crate of the node of `sets` and `message`, whose state holds no set of messages. It
/// compiles without a warning.
fn generates(case: &str, sets: &str, message: &str) -> String {
    let output = generate(case, (sets, message), NONE);
    assert!(output.status.success(), "{case}: {}", stderr(&output));
    let lib = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_codegen")
        .join(format!("limit_{case}/out/limit/src/lib.rs"));
    let compiled = rustc_lib(
        &lib,
        &scratch(&format!("limit_{case}_lib")),
        &["-D", "warnings"],
    );
    assert!(compiled.status.success(), "{case}: {}", stderr(&compiled));
    std::fs::read_to_string(lib).unwrap()
}

/// Asserts that `code` has no index of `Message`, and that its documentation says so with
/// `reason`.
fn lacks_the_index(case: &str, code: &str, reason: &str) {
    assert!(
        !code.contains("impl Message {\n    /// The number of values"),
        "{case}"
    );
    assert!(
        !code.contains("The position of `self` among all values of `Message`"),
        "{case}"
    );
    let doc: Vec<&str> = code
        .lines()
        .filter_map(|line| line.strip_prefix("//! "))
        .collect();
    let doc = doc.join(" ");
    let said = format!(
        "It leaves out the index of `Message` (`COUNT`, `index` and `from_index`). The generator \
         prints none for {reason}"
    );
    assert!(doc.contains(&said), "{case}: {doc}");
}

/// No further field of the state.
const NONE: (&str, &str) = ("", "");

/// A set of messages as a field of the state, initially empty.
const HISTORY: (&str, &str) = (", h : SUBSET Message", ", h |-> {}");

#[test]
fn numbers_a_union_of_2_to_the_20_values() {
    let full = "[tag : {\"A\"}, a : V, b : V]";
    let code = generates("full_sent", "V == 0..1023", full);
    assert!(code.contains("pub const COUNT: usize = 1048576;"));
    assert!(code.contains("The position of `self` among all values of `Message`"));
    assert!(!code.contains("It leaves out"));
    let held = generate("full_held", ("V == 0..1023", full), HISTORY);
    assert!(held.status.success(), "{}", stderr(&held));
}

#[test]
fn refuses_one_value_more_only_where_a_set_holds_messages() {
    let sets = "V == 0..1023";
    let more = "[tag : {\"A\"}, a : V, b : V] \\cup [tag : {\"B\"}]";
    let reason = "Message, a type of 1048577 values: an index numbers at most 2^20 (1048576)";
    refuses(
        "more_held",
        (sets, more),
        HISTORY,
        &format!("Limit.tla:4:1: not translated: {reason}"),
    );
    lacks_the_index("more_sent", &generates("more_sent", sets, more), reason);
}

#[test]
fn counts_a_union_of_any_size() {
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
        let reason = format!("Message, a type of {count} values: an index numbers");
        let held = format!("{case}_held");
        refuses(
            &held,
            (sets, &message),
            HISTORY,
            &format!("Limit.tla:4:1: not translated: {reason}"),
        );
        lacks_the_index(case, &generates(case, sets, &message), &reason);
    }
}

#[test]
fn refuses_a_field_no_index_numbers_only_where_a_set_holds_messages() {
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
        let reason = format!("the field n of the variant \"A\" of Message, which holds {what}");
        refuses(
            &format!("{case}_held"),
            (sets, &message),
            HISTORY,
            &format!("Limit.tla:6:39: not translated: {reason}"),
        );
        lacks_the_index(case, &generates(case, sets, &message), &reason);
    }
}

#[test]
fn refuses_sequences_of_two_types_that_print_as_one_name() {
    refuses(
        "seq_clash",
        (
            "Bool == {\"x\", \"y\"}",
            "[tag : {\"A\"}, a : BSeq(Bool, 2), b : BSeq(BOOLEAN, 2)]",
        ),
        NONE,
        "not translated: the sequences of Bool (Limit.tla:4) and of bool, which both print as the \
         type BoolSeq2",
    );
}
