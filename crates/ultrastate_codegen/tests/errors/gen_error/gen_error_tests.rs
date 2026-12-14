// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

use ultrastate_codegen::GenError;
use ultrastate_tla::{Location, ObligationError};

#[test]
fn usage_shows_its_message() {
    assert_eq!(GenError::Usage("bad".to_owned()).to_string(), "bad");
}

#[test]
fn unsupported_names_the_construct_after_its_location() {
    let at = GenError::Unsupported {
        construct: "SUBSET of SUBSET".to_owned(),
        location: Some(Location::new("Spec", 3, 7)),
    };
    assert_eq!(
        at.to_string(),
        "Spec.tla:3:7: not translated: SUBSET of SUBSET"
    );
    let nowhere = GenError::Unsupported {
        construct: "Seq".to_owned(),
        location: None,
    };
    assert_eq!(nowhere.to_string(), "not translated: Seq");
}

#[test]
fn range_shows_what_overflows() {
    let error = GenError::Range {
        what: "`a * b` may take values outside i32".to_owned(),
        location: Some(Location::new("Spec", 1, 2)),
    };
    assert_eq!(
        error.to_string(),
        "Spec.tla:1:2: `a * b` may take values outside i32"
    );
}

#[test]
fn evaluation_names_the_definition() {
    let error = GenError::Evaluation {
        what: "Message".to_owned(),
        message: "division by zero".to_owned(),
    };
    assert_eq!(
        error.to_string(),
        "tla-rs could not evaluate Message: division by zero"
    );
}

#[test]
fn obligations_name_the_failure() {
    let error = GenError::from(ObligationError::StepShape {
        what: "no CASE".to_owned(),
        location: None,
    });
    assert_eq!(
        error.to_string(),
        "an obligation fails: Step(s, e) must be a CASE over e.tag: no CASE"
    );
}

#[test]
fn not_generated_tells_to_move_the_file() {
    let error = GenError::NotGenerated(PathBuf::from("src/hand.rs"));
    assert_eq!(
        error.to_string(),
        "src/hand.rs is not generated: move it out of the crate's folder before generating"
    );
}

#[test]
fn io_rustfmt_and_internal_show_their_message() {
    let io = GenError::Io {
        path: PathBuf::from("a.rs"),
        message: "denied".to_owned(),
    };
    assert_eq!(io.to_string(), "a.rs: denied");
    assert_eq!(
        GenError::Rustfmt("rustfmt: x".to_owned()).to_string(),
        "rustfmt: x"
    );
    assert_eq!(
        GenError::Internal("lost".to_owned()).to_string(),
        "a fault of the generator: lost"
    );
}

#[test]
fn panic_path_lists_the_helpers() {
    let error = GenError::PanicPath {
        object: PathBuf::from("x.o"),
        helpers: vec![
            "core::panicking::panic".to_owned(),
            "panic_bounds_check".to_owned(),
        ],
    };
    assert_eq!(
        error.to_string(),
        "x.o references panic helpers: core::panicking::panic, panic_bounds_check"
    );
}

#[test]
fn is_an_error() {
    let error: Box<dyn std::error::Error> = Box::new(GenError::Usage("u".to_owned()));
    assert_eq!(error.to_string(), "u");
}
