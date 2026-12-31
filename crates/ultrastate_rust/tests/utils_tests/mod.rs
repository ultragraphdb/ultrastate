// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Shared test helpers for `ultrastate_rust`.

use std::path::Path;

use ultrastate_rust::RocqTool;

/// Returns `true` when pinned `rocq` matching `rocq-version` is available on `PATH`.
pub fn has_rocq(test: &str) -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let ok = RocqTool::find(root, None, None).is_ok();
    if !ok {
        eprintln!("{test}: skipped, as pinned `rocq` is not installed");
    }
    ok
}
