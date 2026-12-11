// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `DrawingError`.

use std::path::PathBuf;
use ultrastate_statechart::DrawingError;

#[test]
fn each_drawing_error_names_its_file_and_how_to_write_the_drawing() {
    let path = PathBuf::from("m.txt");
    let write = DrawingError::Write {
        path: path.clone(),
        reason: String::from("denied"),
    };
    assert_eq!(write.to_string(), "m.txt: denied");
    let read = DrawingError::Read {
        path: path.clone(),
        reason: String::from("missing"),
    };
    assert_eq!(
        read.to_string(),
        "m.txt: missing; ULTRASTATE_REDRAW=1 writes the drawing"
    );
    let differs = DrawingError::Differs {
        path,
        line: 3,
        drawn: Some(String::from("a\n")),
        kept: None,
    };
    assert_eq!(
        differs.to_string(),
        "m.txt is not the drawing; its line 3 differs:\n  drawn: Some(\"a\\n\")\n  kept:  None\nULTRASTATE_REDRAW=1 writes the drawing, to be reviewed with the declaration"
    );
    assert!(has_no_source(&write));
}

/// Whether `error` is an error with no source.
fn has_no_source<E: std::error::Error>(error: &E) -> bool {
    error.source().is_none()
}
