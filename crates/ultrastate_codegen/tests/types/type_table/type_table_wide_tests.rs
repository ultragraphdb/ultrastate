// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a constant lists, and what it holds as a range: up to 65,536 values, and more.

use std::path::PathBuf;
use std::process::Output;

use crate::utils_tests::{
    assert_code_contains, fixture, run_gen, rustc_lib, scratch, spec_scratch, stderr,
};

/// The output of `gen` on a node with the field `fields`, initially `init`, whose step chooses a
/// value of `V`, the set `set`; and the crate's file.
fn generate(case: &str, set: &str, (fields, init): (&str, &str)) -> (Output, PathBuf) {
    let (spec, out) = spec_scratch(&format!("wide_{case}"), &fixture("nodes"));
    let module = format!(
        "---- MODULE Wide ----\nEXTENDS Integers, Sequences, BoundedSeq\nV == {set}\n\
         Message == [tag : {{\"A\"}}, a : V]\nLocalEvent == [tag : {{\"L\"}}, a : V]\n\
         Event == LocalEvent \\cup Message\nNode == [x : V{fields}]\n\
         NodeOut == [node : Node, out : BSeq(Message, 1)]\nInitNode(p) == [x |-> 2{init}]\n\
         Step(s, e) ==\n  CASE e.tag = \"A\" ->\n         [node |-> [s EXCEPT !.x = CHOOSE v \\in V : v >= e.a /\\ v # s.x],\n          \
         out |-> <<>>]\n    [] e.tag = \"L\" -> [node |-> s, out |-> <<>>]\n====\n"
    );
    std::fs::write(spec.join("Wide.tla"), module).unwrap();
    std::fs::write(spec.join("Wide.cfg"), "").unwrap();
    let output = run_gen(&[
        "--skip_obligations",
        "--folder_out_name=wide",
        spec.to_str().unwrap(),
        spec.join("Wide.cfg").to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    (output, out.join("wide/src/lib.rs"))
}

/// The code of the crate, which compiles without a warning.
fn code(case: &str, set: &str) -> String {
    let (output, lib) = generate(case, set, ("", ""));
    assert!(output.status.success(), "{case}: {}", stderr(&output));
    let compiled = rustc_lib(
        &lib,
        &scratch(&format!("wide_{case}_lib")),
        &["-D", "warnings"],
    );
    assert!(compiled.status.success(), "{case}: {}", stderr(&compiled));
    std::fs::read_to_string(lib).unwrap()
}

#[test]
fn lists_65536_values() {
    let code = code("listed", "0..65535");
    assert_code_contains(&code, "pub const V: [i32; 65536] = [0, 1, 2,");
    assert_code_contains(&code, "pub const LOCAL_EVENT: [Event; 65536] = [");
    assert_code_contains(&code, "V.iter().copied().find(");
    assert!(!code.contains("It leaves out"));
}

#[test]
fn holds_one_value_more_as_a_range() {
    let code = code("range", "(-1)..65535");
    assert_code_contains(
        &code,
        "pub const V: core::ops::RangeInclusive<i32> = -1..=65535;",
    );
    assert_code_contains(&code, "(-1..=65535).find(");
    assert!(!code.contains("LOCAL_EVENT"));
    assert!(code.contains("It leaves out the list of the values of `LocalEvent`"));
}

#[test]
fn lists_a_domain_with_a_gap_whatever_its_size() {
    let at_limit = code("gap", "(0..65536) \\ {1}");
    assert_code_contains(&at_limit, "pub const V: [i32; 65536] = [0, 2, 3,");
    let past = code("wide_gap", "(0..65537) \\ {1}");
    assert_code_contains(&past, "pub const V: [i32; 65537] = [0, 2, 3,");
}

#[test]
fn refuses_a_function_over_more_than_a_constant_lists() {
    let field = (", f : [V -> BOOLEAN]", ", f |-> [v \\in V |-> FALSE]");
    let local = (
        ", f : BOOLEAN",
        ", f |-> LET g == [v \\in V |-> TRUE] IN g[p]",
    );
    for (case, state) in [("field", field), ("expression", local)] {
        let (output, _) = generate(case, "0..65536", state);
        assert_eq!(output.status.code(), Some(1), "{case}");
        assert!(
            stderr(&output).contains("not translated: a function over more than 65536 values"),
            "{case}: {}",
            stderr(&output)
        );
    }
}
