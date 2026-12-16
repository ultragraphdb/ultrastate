// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_reads::SourceError;

#[test]
fn each_error_names_its_file_and_cause() {
    let file = "src/a.rs".to_owned();
    let syntax = SourceError::Syntax {
        file: file.clone(),
        message: "expected `;`".to_owned(),
    };
    assert_eq!(syntax.to_string(), "src/a.rs does not parse: expected `;`");
    let what = "a static".to_owned();
    let forbidden = SourceError::Forbidden { file, what };
    assert_eq!(forbidden.to_string(), "src/a.rs holds a static");
    assert_eq!(
        SourceError::Shape("no step".to_owned()).to_string(),
        "no step"
    );
}
