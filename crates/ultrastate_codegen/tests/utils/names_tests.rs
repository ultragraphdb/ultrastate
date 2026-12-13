// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/names.rs`, compiled into the library: the helpers are internal.

use ultrastate_tla::Location;

use crate::utils::names::{cite, is_keyword, pascal, pascal_of, snake, upper};

#[test]
fn snake_breaks_before_each_capital() {
    assert_eq!(snake("lastTried"), "last_tried");
    assert_eq!(snake("NoBallot"), "no_ballot");
    assert_eq!(snake("x"), "x");
    assert_eq!(snake("low_level"), "low_level");
    assert_eq!(snake("lowLevel"), "low_level");
}

#[test]
fn upper_is_snake_in_capitals() {
    assert_eq!(upper("NoBallot"), "NO_BALLOT");
    assert_eq!(upper("Lo"), "LO");
    assert_eq!(upper("LO"), "L_O");
    assert_eq!(upper("Dom"), "DOM");
}

#[test]
fn pascal_capitalizes_the_first_character() {
    assert_eq!(pascal("idle"), "Idle");
    assert_eq!(pascal("Set"), "Set");
    assert_eq!(pascal(""), "");
    assert_eq!(pascal_of("last_vote"), "LastVote");
    assert_eq!(pascal_of("set"), "Set");
}

#[test]
fn cites_module_and_line() {
    assert_eq!(
        cite(&Location::new("SynodPriest", 38, 5)),
        "SynodPriest.tla:38"
    );
}

#[test]
fn keywords_are_the_rust_keywords() {
    for word in ["type", "match", "ref", "in", "gen", "Self", "yield"] {
        assert!(is_keyword(word), "{word}");
    }
    for word in ["q", "types", "matches", "In", "self_"] {
        assert!(!is_keyword(word), "{word}");
    }
}
