// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Runs each case in a child process of this test binary, filtered to that case.

use std::path::PathBuf;
use std::process::Command;

use ultrastate_tla::TlaModel;

/// The variable that names the case a child process runs.
const CASE: &str = "ULTRASTATE_TYPES_CASE";

/// Runs `body` if this process is the child for the test `name` of `module`, as
/// `module_path!` gives it; otherwise runs the child and requires it to pass its one test.
pub fn in_own_process(module: &str, name: &str, body: impl FnOnce()) {
    let module = module.split_once("::").map_or("", |(_, inner)| inner);
    if std::env::var(CASE).as_deref() == Ok(name) {
        body();
        return;
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([&format!("{module}::{name}"), "--exact", "--nocapture"])
        .env(CASE, name)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{name}:\n{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed"), "{name} did not run:\n{stdout}");
}

/// The model of the configuration `config`, relative to `tests/fixtures`.
pub fn load(config: &str) -> TlaModel {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(config);
    TlaModel::load(&path).unwrap()
}
