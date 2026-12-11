// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `QModelError`.

use ultrastate_statechart::QModelError;

#[test]
fn each_qmodel_error_names_what_the_format_does_not_take() {
    let name = QModelError::NotAName {
        name: String::from("9lives"),
    };
    assert_eq!(name.to_string(), "`9lives` is no name of the QModel format");
    assert_eq!(
        QModelError::CatchAll.to_string(),
        "`CATCH_ALL` is the QModel format's trigger of any signal, and no signal's name"
    );
    assert!(has_no_source(&QModelError::CatchAll));
}

/// Whether `error` is an error with no source.
fn has_no_source<E: std::error::Error>(error: &E) -> bool {
    error.source().is_none()
}
