// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_codegen::GeneratedFile;

#[test]
fn holds_its_path_and_body() {
    let file = GeneratedFile::new("src/lib.rs", "pub fn f() {}\n".to_owned());
    assert_eq!(file.path(), Path::new("src/lib.rs"));
    assert_eq!(file.body(), "pub fn f() {}\n");
}
