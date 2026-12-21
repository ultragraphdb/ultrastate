// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::{reads, reads_in, reads_with, CORE};

/// An arm that binds a place by `at` and runs `write`.
fn place(at: &str, write: &str) -> String {
    format!("quiet({{ let mut r = s; if let Some(slot) = {at} {{ {write} }} r }})")
}

const VOTES: &str = "at_mut(&mut r.votes, x)";

#[test]
fn an_item_or_its_field_is_written_without_a_read() {
    assert_eq!(reads(&place(VOTES, "*slot = x;")), "");
    assert_eq!(reads(&place(VOTES, "slot.got = true;")), "");
}

#[test]
fn a_core_that_computes_in_i64_writes_an_item_without_a_read() {
    let wide = CORE.replace("i32", "i64");
    assert_eq!(reads_in(&wide, "", &place(VOTES, "*slot = x;")), "");
    let other = wide.replace("a.get_mut(k)", "a.get_mut(0)");
    let read = reads_in(&other, "", &place(VOTES, "*slot = x;"));
    assert_eq!(read, "! an expression is not followed");
}

#[test]
pub fn the_index_the_value_and_the_item_are_read_where_used() {
    assert_eq!(
        reads(&place("at_mut(&mut r.votes, s.me)", "*slot = s.bal;")),
        "bal me"
    );
    assert_eq!(reads(&place(VOTES, "*slot = slot.dec;")), "votes");
    assert_eq!(reads(&place(VOTES, "*slot = *slot;")), "votes");
    assert_eq!(reads(&place(VOTES, "slot.got = slot.got;")), "votes");
}

#[test]
pub fn a_copy_of_a_field_is_read_when_written_in_part() {
    let body = "{ let mut a = s.votes; if let Some(p) = at_mut(&mut a, 1) { *p = x; } quiet(s) }";
    assert_eq!(reads(body), "votes");
    let other = "{ let mut a = x; if let Some(p) = at_mut(&mut a, 1) { *p = x; } quiet(s) }";
    assert_eq!(reads(other), "");
}

#[test]
pub fn a_write_that_is_not_to_a_place_reads_the_whole_node() {
    let unknown = "! an assignment is not followed";
    assert_eq!(reads("{ let mut r = s; r = x; quiet(r) }"), unknown);
    assert_eq!(
        reads("{ let mut r = s; r.votes.got = x; quiet(r) }"),
        unknown
    );
    assert_eq!(reads("{ let mut r = s; *r = x; quiet(r) }"), unknown);
    assert_eq!(reads("{ let mut r = s; r[0] = x; quiet(r) }"), unknown);
    assert_eq!(reads("{ let mut o = quiet(s); o.out = x; o }"), unknown);
    // The fields of a sequence's struct: a sequence is written whole.
    assert_eq!(reads(&place(VOTES, "slot.len = 0;")), unknown);
    assert_eq!(reads(&place(VOTES, "slot.items = x;")), unknown);
}

#[test]
pub fn only_the_one_function_known_gives_a_place() {
    let function = |name: &str, bound: &str, body: &str| {
        format!(
            "/// A place.
            pub(crate) fn {name}<T{bound}, const L: usize>(a: &mut [T; L], i: i32) -> Option<&mut T> {{
                {body}
            }}"
        )
    };
    let body = "let found = usize::try_from(i).ok().filter(|&k| k < L);
        debug_assert!(found.is_some(), \"a key in the function's domain (T3)\");
        found.and_then(|k| a.get_mut(k))";
    let reads = |item: &str| reads_with(item, &place("place(&mut r.votes, x)", "*slot = x;"));
    let unknown = "! an expression is not followed";
    // The known function has one name too: another may be one of the standard library's.
    for item in [
        function("place", "", body),
        function("place", ": Ord", body),
        // It reverses the items, and reads none.
        function("place", "", "a.iter_mut().rev().nth(0)"),
        function("place", "", "a.get_mut(0)"),
    ] {
        assert_eq!(reads(&item), unknown, "{item}");
    }
    assert_eq!(reads(""), "! the function place is not followed");
}

#[test]
pub fn a_place_is_bound_by_some_of_a_field_of_the_node() {
    let unknown = "! an expression is not followed";
    for at in [
        "at_mut(&mut s.votes.got, x)",
        "at_mut(&mut r, x)",
        "at_mut(&mut r.votes[0], x)",
        "Seq::place(&mut r.votes, x)",
    ] {
        assert!(reads(&place(at, "*slot = x;")).contains('!'), "{at}");
    }
    // A place in a copy made for the call is none in the node.
    assert_eq!(
        reads(&place("at_mut(r.votes, x)", "slot.got = x;")),
        "votes"
    );
    let nested = "{ let mut r = s; if let Some((a, b)) = at_mut(&mut r.votes, x) { } quiet(r) }";
    assert_eq!(reads(nested), unknown);
    let none = "{ let mut r = s; if let None = at_mut(&mut r.votes, x) { } quiet(r) }";
    assert_eq!(reads(none), unknown);
}
