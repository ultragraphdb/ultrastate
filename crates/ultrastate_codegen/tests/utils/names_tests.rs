// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The unit tests of `src/utils/names.rs`, compiled into the library: the helpers are internal.

use ultrastate_tla::Location;

use crate::utils::names::{
    cite, is_keyword, is_variant_name, pascal, pascal_of, snake, upper, variant_name,
};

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
fn a_variant_name_joins_the_capitalized_runs_of_letters_and_digits() {
    assert_eq!(variant_name("view-change"), "ViewChange");
    assert_eq!(variant_name("viewChange"), "ViewChange");
    assert_eq!(variant_name("NextBallot"), "NextBallot");
    assert_eq!(variant_name("idle"), "Idle");
    assert_eq!(variant_name("start view_change 2"), "StartViewChange2");
    assert_eq!(variant_name("-"), "");
}

#[test]
fn a_variant_name_starts_with_a_letter_and_is_no_keyword() {
    for name in ["ViewChange", "Idle", "A2"] {
        assert!(is_variant_name(name), "{name}");
    }
    for name in ["", "2nd", "Self"] {
        assert!(!is_variant_name(name), "{name}");
    }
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
