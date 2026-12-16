// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Scratch folders of the tests, below cargo's temporary folder of the test targets, and copies
//! of a specification in them.

use std::path::{Path, PathBuf};

use ultrastate_tla::SpecPaths;

/// An empty folder `name`.
pub fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("ultrastate_codegen")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The empty folder `name` holding `spec/`, a copy of the modules and configurations of the
/// specification folder `spec` and of its `lib/`, and the empty folder `out/`: the copy and
/// `out/`. Where a `config.path` beside `spec` names them, the library and the models are copied
/// from the folders it names, the models into `spec/config/`, and the copy gets a `config.path`.
pub fn spec_scratch(name: &str, spec: &Path) -> (PathBuf, PathBuf) {
    let dir = scratch(name);
    let (copy, out) = (dir.join("spec"), dir.join("out"));
    copy_modules(spec, &copy);
    let folder = spec.parent().unwrap();
    if folder.join(SpecPaths::FILE).is_file() {
        let paths = SpecPaths::read(folder).unwrap();
        copy_modules(paths.lib(), &copy.join("lib"));
        copy_modules(paths.config(), &copy.join("config"));
        let text = "spec = spec\nconfig = spec/config\nlib = spec/lib\npaper = paper\nout = out\n";
        std::fs::write(dir.join(SpecPaths::FILE), text).unwrap();
    } else {
        copy_modules(&spec.join("lib"), &copy.join("lib"));
    }
    std::fs::create_dir_all(&out).unwrap();
    (copy, out)
}

/// Copies the `.tla` and `.cfg` files of the folder `from` into the folder `to`; nothing if
/// `from` does not exist.
fn copy_modules(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    std::fs::create_dir_all(to).unwrap();
    for entry in entries {
        let path = entry.unwrap().path();
        let module = matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("tla" | "cfg")
        );
        if module && path.is_file() {
            let _bytes: u64 = std::fs::copy(&path, to.join(path.file_name().unwrap())).unwrap();
        }
    }
}
