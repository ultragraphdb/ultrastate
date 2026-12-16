// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{reads, reads_with};

#[test]
fn a_function_of_the_core_reads_what_its_body_reads() {
    let items = "
        fn low(s: Node, k: u8) -> bool { s.bal < k }
        fn all(t: Node) -> bool { low(t, t.me) }
        fn first(a: u8, b: u8) -> u8 { a }";
    assert_eq!(
        reads_with(items, "if all(s) { quiet(s) } else { quiet(s) }"),
        "bal me"
    );
    // An argument no expression of the body uses is not read.
    assert_eq!(
        reads_with(items, "Out { node: s, out: first(s.me, s.bal) }"),
        "me"
    );
}

#[test]
fn a_constructor_and_an_associated_function_read_their_arguments() {
    assert_eq!(reads("Out { node: s, out: Some(s.me) }"), "me");
    assert_eq!(
        reads("Out { node: s, out: Seq::from_fn(2, |k| s.bal) }"),
        "bal"
    );
}

#[test]
fn a_call_not_followed_reads_the_whole_node() {
    let items = "
        fn twice() {} fn twice() {}
        fn again(s: Node) -> Node { again(s) }
        fn pair((a, b): (u8, u8)) -> u8 { a }
        fn one(a: u8) -> u8 { a }";
    for (call, why) in [
        ("other(x)", "the function other"),
        ("twice()", "the function twice"),
        ("again(s)", "the recursion of again"),
        ("pair(x)", "the signature of pair"),
        ("one(x, x)", "the signature of one"),
        ("(|k| k)(x)", "a call of a value"),
        ("x(1)", "a call of a variable"),
        ("assert!(x == 0, \"{s:?}\")", "a macro"),
    ] {
        let body = format!("{{ let y = {call}; quiet(s) }}");
        assert_eq!(
            reads_with(items, &body),
            format!("! {why} is not followed"),
            "{call}"
        );
    }
}

#[test]
fn an_assertion_reads_its_condition() {
    assert_eq!(
        reads("{ debug_assert!(s.me < 3, \"a node\"); quiet(s) }"),
        "me"
    );
    assert_eq!(reads("{ let y = assert!(s.bal < 3); quiet(s) }"), "bal");
}
