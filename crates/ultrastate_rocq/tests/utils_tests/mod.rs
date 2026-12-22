// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod case;
mod example;
#[cfg(test)]
pub mod rocq;

pub use case::{Case, cell_decided, cell_property, cell_refused, definition};
pub use example::Example;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use ultrastate_rocq::{CaseLimits, Cases, Translation};

/// The folder of an example, such as `raft/raft_transfer`.
pub fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

/// The `rocq` folder of the raft example.
pub fn raft_rocq() -> PathBuf {
    example("raft/raft_transfer").join("rocq")
}

/// The limits of the cases the tests compute: every pair at `Two.cfg`, few states.
pub fn small_limits() -> CaseLimits {
    CaseLimits::new(700, 100, 7)
}

/// The cases of the raft example at [`small_limits`], computed once.
pub fn raft_cases() -> &'static Cases {
    static CASES: OnceLock<Cases> = OnceLock::new();
    CASES.get_or_init(|| {
        let rocq = raft_rocq();
        let translation = Translation::read(&rocq).unwrap();
        Cases::compute(&rocq, &translation, &small_limits()).unwrap()
    })
}

/// A new empty folder of the name `name` for this process.
pub fn scratch(name: &str) -> PathBuf {
    let folder = std::env::temp_dir()
        .join("ultrastate_rocq_tests")
        .join(format!("{name}-{}", std::process::id()));
    if folder.exists() {
        std::fs::remove_dir_all(&folder).unwrap();
    }
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

/// A copy of the example `name`'s `rocq` and `spec` folders in the scratch folder `scratch`;
/// returns the copied `rocq` folder.
pub fn copied_example(name: &str, scratch: &Path) -> PathBuf {
    copied(&example(name), scratch)
}

/// The `rocq` folder of the fixture of a single machine, a table of timers.
pub fn timers_rocq() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/rocq/timers/rocq")
}

/// As [`copied_example`], of the fixture of [`timers_rocq`].
pub fn copied_timers(scratch: &Path) -> PathBuf {
    copied(&timers_rocq().join(".."), scratch)
}

fn copied(source: &Path, scratch: &Path) -> PathBuf {
    for part in ["rocq", "spec"] {
        copy_folder(&source.join(part), &scratch.join(part));
    }
    scratch.join("rocq")
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "out") {
                copy_folder(&path, &target);
            }
        } else {
            let _bytes = std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// `text` with `old`, which it holds once, replaced by `new`.
pub fn replaced(text: &str, old: &str, new: &str) -> String {
    assert_eq!(
        text.matches(old).count(),
        1,
        "{old:?} is not in the text once"
    );
    text.replacen(old, new, 1)
}

/// The file at `path` with `old` replaced by `new`.
pub fn replace_in(path: &Path, old: &str, new: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    std::fs::write(path, replaced(&text, old, new)).unwrap();
}

/// `rocq_gen` run with `args`.
pub fn rocq_gen(args: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rocq_gen"))
        .args(args)
        .output()
        .unwrap()
}
