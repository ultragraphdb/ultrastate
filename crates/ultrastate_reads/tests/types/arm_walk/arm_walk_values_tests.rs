// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::reads;

const WHOLE: &str = "! a use of the whole node";

#[test]
fn a_node_passed_on_is_not_read() {
    assert_eq!(reads("quiet(s)"), "");
    assert_eq!(reads("{ let t = s; let u: Node = (&t); quiet(*u) }"), "");
    assert_eq!(
        reads("if x == 1 { quiet(s) } else { quiet({ let mut r = s; r.bal = x; r }) }"),
        ""
    );
    assert_eq!(reads("match x { 0 => quiet(s), _ => quiet(s) }"), "");
}

/// Each arm of `arms` reads the fields beside it.
fn assert_reads(arms: &[(&str, &str)]) {
    for (body, fields) in arms {
        assert_eq!(reads(body), *fields, "{body}");
    }
}

#[test]
pub fn a_condition_reads_the_fields_it_tests() {
    assert_reads(&[
        ("if s.me == x { quiet(s) } else { quiet(s) }", "me"),
        ("if !(s.me == x) { quiet(s) } else { quiet(s) }", "me"),
        ("match s.status { 0 => quiet(s), _ => quiet(s) }", "status"),
        (
            "match x { y if s.bal == y => quiet(s), _ => quiet(s) }",
            "bal",
        ),
        ("{ if s.me == 0 { x; } quiet(s) }", "me"),
        ("{ if let Some(y) = s.log.last() { y; } quiet(s) }", "log"),
    ]);
}

#[test]
pub fn a_message_reads_the_fields_it_holds() {
    assert_reads(&[
        (
            "Out { node: s, out: s.log.item(i32::from(s.bal)) }",
            "bal log",
        ),
        (
            "Out { node: s, out: (s.me, [s.bal, 1], [s.status; 2]) }",
            "bal me status",
        ),
        ("Out { node: s, out: s.votes[s.me] }", "me votes"),
        (
            "Out { node: s, out: (s.me..s.bal).any(|k| k == s.status) }",
            "bal me status",
        ),
        (
            "Out { node: s, out: x.iter().map(|&(a, _)| a + s.votes.got).count() }",
            "votes",
        ),
        ("Out { node: s, out: s.votes.got.deep }", "votes"),
        (
            "Out { node: s, out: if x == 0 { s.me } else { s.bal } }",
            "bal me",
        ),
        (
            "Out { node: s, out: match x { 0 => s.me, 1 | 2 => s.bal, 3..=4 => s.status } }",
            "bal me status",
        ),
    ]);
}

#[test]
pub fn a_field_copied_into_another_or_taken_apart_is_read() {
    assert_reads(&[
        ("{ let mut r = s; r.bal = s.me; quiet(r) }", "me"),
        ("{ let Slot { got, .. } = s.votes; quiet(s) }", "votes"),
    ]);
}

#[test]
fn a_field_bound_or_written_and_not_used_is_not_read() {
    assert_eq!(reads("{ let b = s.bal; quiet(s) }"), "");
    assert_eq!(reads("{ let mut r = s; r.bal = 0; quiet(r) }"), "");
}

#[test]
pub fn an_arm_that_gives_a_field_reads_it() {
    assert_eq!(reads("s.bal"), "bal");
}

#[test]
pub fn an_inner_variable_hides_an_outer_one_only_in_its_block() {
    assert_eq!(
        reads("{ let b = { let s = x; s.bal }; Out { node: s, out: b } }"),
        ""
    );
    assert_eq!(
        reads("{ { let s = x; s.bal; } Out { node: s, out: s.bal } }"),
        "bal"
    );
    assert_eq!(
        reads("{ x.any(|s| s.bal == 0); Out { node: s, out: s.me } }"),
        "me"
    );
}

#[test]
pub fn the_whole_node_used_is_read_whole() {
    for body in [
        "if s == x { quiet(x) } else { quiet(x) }",
        "Out { node: s, out: Some(s) }",
        "Out { node: s, out: (s, 1) }",
        "Out { node: s, out: s.digest() }",
        "Out { node: s, out: x.any(|k| s) }",
        "if x == 0 { quiet(s) } else { x }",
        "Out { node: quiet(s).node, out: x }",
        "{ let Node { me, .. } = s; quiet(s) }",
        "Out { node: s, out: s.0 }",
        "Out { node: s, out: Out { node: quiet(s), out: x } }",
    ] {
        assert_eq!(reads(body), WHOLE, "{body}");
    }
}

#[test]
pub fn a_construct_not_followed_reads_the_whole_node() {
    for (body, what) in [
        (
            "{ let mut k = 0; k += s.me; quiet(s) }",
            "a compound assignment",
        ),
        ("{ while x { } quiet(s) }", "an expression"),
        ("{ for k in x { } quiet(s) }", "an expression"),
        ("{ return quiet(s); }", "an expression"),
        ("{ let r = &mut s; quiet(s) }", "an expression"),
        (
            "{ if x == 0 && let Some(y) = x { } quiet(s) }",
            "an expression",
        ),
        ("{ let y; quiet(s) }", "a variable without a value"),
        (
            "{ let Some(y) = x else { quiet(s) }; quiet(s) }",
            "let ... else",
        ),
        ("{ fn f() {} quiet(s) }", "an item in a block"),
        ("{ let [y, z] = x; quiet(s) }", "a pattern"),
        ("Node { me: x, ..s }", "a struct update"),
    ] {
        assert_eq!(reads(body), format!("! {what} is not followed"), "{body}");
    }
}

#[test]
fn every_pattern_followed_binds_its_variables() {
    for pat in [
        "s",
        "&s",
        "(s)",
        "(s, _)",
        "Some(s)",
        "E { s, .. }",
        "y @ Some(s)",
    ] {
        let body = format!("Out {{ node: s, out: match x {{ {pat} => s.bal, _ => 0 }} }}");
        assert_eq!(reads(&body), "", "{pat}");
    }
    assert_eq!(reads("Out { node: s, out: x.map(|s: u8| s.bal) }"), "");
}
