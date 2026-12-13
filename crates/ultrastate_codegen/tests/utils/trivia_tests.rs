// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/trivia.rs`, compiled into the library: the scan is internal.

use crate::utils::trivia::{keyword_at, skip_trivia};

#[test]
fn skips_white_space_and_both_comments() {
    assert_eq!(skip_trivia("a  \n\t IN b", 1, b""), 6);
    assert_eq!(skip_trivia("a \\* line\n  IN", 1, b""), 12);
    assert_eq!(skip_trivia("a (* block *) IN", 1, b""), 14);
    assert_eq!(skip_trivia("a", 1, b""), 1);
    assert_eq!(skip_trivia("ab", 0, b""), 0);
}

#[test]
fn a_block_comment_nests() {
    assert_eq!(skip_trivia("(* a (* b *) c *) IN", 0, b""), 18);
    // An unclosed comment runs to the end, as a line comment without a newline does.
    assert_eq!(skip_trivia("(* (* *)", 0, b""), 8);
    assert_eq!(skip_trivia("\\* x", 0, b""), 4);
}

#[test]
fn skips_the_extra_bytes_but_not_a_comment_that_starts_with_one() {
    assert_eq!(skip_trivia(") ) IN", 0, b")"), 4);
    assert_eq!(skip_trivia("( x", 0, b")"), 0);
    assert_eq!(skip_trivia("(* c *)(x", 0, b"("), 8);
}

#[test]
fn a_keyword_ends_at_a_character_no_name_holds() {
    assert!(keyword_at("IN x", 0, "IN"));
    assert!(keyword_at("a IN", 2, "IN"));
    assert!(keyword_at("IN(x)", 0, "IN"));
    assert!(!keyword_at("INIT", 0, "IN"));
    assert!(!keyword_at("IN_x", 0, "IN"));
    assert!(!keyword_at("I", 0, "IN"));
    assert!(!keyword_at("IN", 5, "IN"));
}
