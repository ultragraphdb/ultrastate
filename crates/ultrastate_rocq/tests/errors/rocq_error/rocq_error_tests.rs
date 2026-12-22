// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::RocqError;
use ultrastate_tla::Location;

use crate::utils_tests::Case;

#[test]
fn test_new_keeps_what_and_where() {
    let error = RocqError::new("a thing", Some(Location::new("M", 3, 7)));
    assert_eq!(error.what(), "a thing");
    assert_eq!(error.location(), Some(&Location::new("M", 3, 7)));
}

#[test]
fn test_display_puts_the_place_first() {
    let error = RocqError::new("a thing", Some(Location::new("M", 3, 7)));
    assert_eq!(error.to_string(), "M.tla:3:7: a thing");
    assert_eq!(RocqError::new("a thing", None).to_string(), "a thing");
}

#[test]
fn test_a_module_that_tla_rs_cannot_load() {
    let case = Case::cell("error_load")
        .with("Nil == -1", "Nil == -1 +")
        .property("Holds");
    let error = case.refusal();
    assert!(error.location().is_none());
    assert!(
        error
            .what()
            .starts_with("tla-rs could not load the specification"),
        "{error}"
    );
}

#[test]
fn test_a_construct_outside_the_subset_has_its_place() {
    let case = Case::of("error_subset", "Counter")
        .config("CONSTANTS\n  Max = 3\n")
        .property("Holds");
    let error = case.refusal();
    let location = error.location().unwrap();
    assert_eq!(
        (location.module(), location.line()),
        ("Counter", case.line_of("Next =="))
    );
}
