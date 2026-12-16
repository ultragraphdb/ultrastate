// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/code.rs`, compiled into the library: the helpers are internal.

use std::collections::BTreeSet;

use crate::utils::code::{
    atomic, bare, branch_body, calls, calls_or_maps, case_name, case_variant, constructor_name,
    field, free_name, is_simple, is_untyped, paren, rename, unblock, use_count, uses, variant,
    without_literals,
};

#[test]
fn prints_a_variant_with_and_without_fields() {
    assert_eq!(variant("Event", "Reset", ""), "Event(EventCase::Reset)");
    assert_eq!(variant("Event", "Reset", "  "), "Event(EventCase::Reset)");
    assert_eq!(
        variant("Event", "Set", "l: 1"),
        "Event(EventCase::Set { l: 1 })"
    );
}

#[test]
fn prints_a_variant_of_the_case_enum_named_after_its_tag() {
    assert_eq!(case_name("Message"), "MessageCase");
    assert_eq!(case_variant("Event", "Reset", ""), "EventCase::Reset");
    assert_eq!(
        case_variant("Msg", "view-change", "v: 1"),
        "MsgCase::ViewChange { v: 1 }"
    );
}

#[test]
fn a_constructor_is_the_tag_in_snake_case_clear_of_keywords_and_methods() {
    assert_eq!(constructor_name("NextBallot"), "next_ballot");
    assert_eq!(constructor_name("view-change"), "view_change");
    assert_eq!(constructor_name("Move"), "move_value");
    assert_eq!(constructor_name("Case"), "case_value");
    assert_eq!(constructor_name("Index"), "index_value");
    assert_eq!(constructor_name("FromIndex"), "from_index_value");
}

#[test]
fn a_name_or_a_literal_is_simple() {
    for code in ["x", "e_l", "(x)", "12", "-3", "(-3)"] {
        assert!(is_simple(code), "{code}");
    }
    for code in ["", "1x", "x + 1", "f(x)", "s.n", "-", "--3"] {
        assert!(!is_simple(code), "{code}");
    }
}

#[test]
fn uses_a_whole_identifier_but_no_field() {
    assert!(uses("e + 1", "e"));
    assert!(uses("f(e)", "e"));
    assert!(uses("e.l", "e"));
    assert!(uses("x_e + e", "e"));
    assert!(!uses("e_l + 1", "e"));
    assert!(!uses("s.e", "e"));
    assert!(!uses("le", "e"));
    assert!(!uses("anything", ""));
}

#[test]
fn uses_no_path_segment_and_no_field_label() {
    assert!(!uses("Message::Set", "Set"));
    assert!(!uses("i32::from(x)", "from"));
    assert!(!uses("Node { at: 1 }", "at"));
    assert!(uses("Node { at: at }", "at"));
    assert!(uses("Set::MAX", "Set"));
    assert!(uses("x: Set", "Set"));
}

#[test]
fn bare_drops_only_parentheses_around_all() {
    assert_eq!(bare(" ((a + b)) "), "a + b");
    assert_eq!(bare("(a) + (b)"), "(a) + (b)");
    assert_eq!(bare("f(x)"), "f(x)");
    assert_eq!(bare("()"), "");
}

#[test]
fn an_operand_without_a_space_outside_brackets_is_atomic() {
    for code in ["x", "f(a, b)", "s.n", "[1, 2]", "(x)"] {
        assert!(atomic(code), "{code}");
    }
    // `atomic` looks through parentheses around all: `(a + b)` is `a + b`.
    for code in [
        "a + b",
        "(a + b)",
        "-x",
        "!x",
        "&x",
        "f(a) + 1",
        "S { a: 1 }",
        "{ let a = 1; a }",
    ] {
        assert!(!atomic(code), "{code}");
    }
}

#[test]
fn paren_wraps_what_is_not_atomic() {
    assert_eq!(paren("a + b"), "(a + b)");
    assert_eq!(paren("((a + b))"), "(a + b)");
    assert_eq!(paren("f(a + b)"), "f(a + b)");
    assert_eq!(paren("-x"), "(-x)");
    assert_eq!(paren("{ let a = f(x); a }"), "({ let a = f(x); a })");
}

#[test]
fn literals_alone_are_untyped() {
    for code in ["7", "(-7)", "(7 + 1) * 2"] {
        assert!(is_untyped(code), "{code}");
    }
    for code in ["N", "i32::from(x)", "x + 1", "()", ""] {
        assert!(!is_untyped(code), "{code}");
    }
}

#[test]
fn unblocks_a_block_that_encloses_all_of_the_code() {
    assert_eq!(unblock("{ let a = 1; a }"), "let a = 1; a");
    assert_eq!(unblock(" { { a } } "), "a");
    assert_eq!(unblock("{ a } == { b }"), "{ a } == { b }");
    assert_eq!(unblock("let a = 1; { a }"), "let a = 1; { a }");
    assert_eq!(unblock("Node { a: 1 }"), "Node { a: 1 }");
}

#[test]
fn calls_a_function_but_not_a_local_of_its_name() {
    assert!(calls("let x = r(1);", "r"));
    assert!(!calls("let r = i - 7; digit(r, 1)", "r"));
    assert!(!calls("x.r(1)", "r"));
    assert!(!calls("Self::r(1)", "r"));
}

#[test]
fn counts_the_uses_of_a_name() {
    assert_eq!(use_count("a + a * f(a)", "a"), 3);
    assert_eq!(use_count("s.a + a_2 + Node { a: 1 }", "a"), 0);
    assert_eq!(use_count("x", ""), 0);
}

#[test]
fn renames_each_use_and_nothing_else() {
    assert_eq!(
        rename(
            "fn sq_2(x: i32) -> i32 { sq_2(x) + s.sq_2 + sq_22 }",
            "sq_2",
            "sq"
        ),
        "fn sq(x: i32) -> i32 { sq(x) + s.sq_2 + sq_22 }"
    );
    assert_eq!(rename("a", "b", "c"), "a");
}

#[test]
fn maps_with_a_function_but_passes_no_local_of_its_name() {
    assert!(calls_or_maps("PRIEST.map(init_node)", "init_node"));
    assert!(calls_or_maps("init_node(p)", "init_node"));
    assert!(!calls_or_maps("digit(r, 1)", "r"));
    assert!(!calls_or_maps("f(r)", "r"));
    assert!(!calls_or_maps("x.map(r_2)", "r"));
    assert!(!calls_or_maps("pub fn acked(&self) -> [Int; 3] {", "acked"));
    assert!(calls_or_maps("fn f() { acked(me, a) }", "acked"));
}

#[test]
fn a_free_name_is_the_stem_until_it_is_taken() {
    let mut taken = BTreeSet::from(["at".to_owned(), "at_value".to_owned()]);
    assert_eq!(free_name("bit", &mut taken), "bit");
    assert_eq!(free_name("bit", &mut taken), "bit_value");
    assert_eq!(free_name("at", &mut taken), "at_value_value");
}

#[test]
fn a_string_literal_holds_no_code() {
    let code = r#"f("at (1)"); g("a \" at(2)", "\\"); at(3)"#;
    assert_eq!(without_literals(code), r#"f(""); g("", ""); at(3)"#);
}

#[test]
fn a_field_given_a_local_of_its_name_is_printed_once() {
    assert_eq!(field("l", "l"), "l");
    assert_eq!(field("l", "l_2"), "l: l_2");
    assert_eq!(field("k", "narrow(k)"), "k: narrow(k)");
}

#[test]
fn a_branch_drops_the_braces_of_a_block_of_locals_alone() {
    assert_eq!(branch_body("{ let a = 1; a + a }"), "let a = 1; a + a");
    assert_eq!(
        branch_body("{ let mut r = s; r.n = 1; r }"),
        "{ let mut r = s; r.n = 1; r }"
    );
    assert_eq!(branch_body("(a + b)"), "a + b");
}
