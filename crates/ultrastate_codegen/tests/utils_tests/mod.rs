// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod code_text;
mod spec_scratch;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

use ultrastate_tla::{SpecPaths, TlaModel};

pub use code_text::{assert_code_contains, assert_code_lacks, code_find, squeezed};
pub use spec_scratch::{scratch, spec_scratch};

/// The repository's root.
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folders of the single-decree Synod example.
pub fn synod_paths() -> SpecPaths {
    SpecPaths::read(&repo().join("examples/paxos/paxos_single")).unwrap()
}

/// The folder of the single-decree Synod specification.
pub fn synod_spec() -> PathBuf {
    synod_paths().spec().to_path_buf()
}

/// The copy of the Synod specification folder this process loads its model from, made once in
/// the scratch folder `synod`.
pub fn synod_copy() -> &'static Path {
    static COPY: OnceLock<PathBuf> = OnceLock::new();
    COPY.get_or_init(|| spec_scratch("synod", &synod_spec()).0)
}

/// The model configuration of the committed crate, in the copy of the Synod specification
/// folder.
pub fn synod_config() -> PathBuf {
    synod_copy().join("config/MCSynodCluster.cfg")
}

/// An empty folder `name` beside the copy of the Synod specification folder, for `gen` to
/// write into.
pub fn synod_out(name: &str) -> PathBuf {
    let dir = synod_copy().parent().unwrap().join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

// `cluster_driver.rs` belongs to the test targets that hold a cluster fixture's model, and
// `check_workspace.rs` and `alpha_counts.rs` to the test target that builds the fixtures' check
// crates; each includes its files by path, as other test targets include `spec_scratch.rs` and
// `code_text.rs`.

/// The committed crate `paxos_single`.
pub fn committed_crate() -> PathBuf {
    synod_paths().out().join("paxos_single")
}

/// The fixture `file`.
pub fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(file)
}

/// The Synod model, loaded from `synod_config()`: the one model this test process holds.
pub fn synod_model() -> &'static TlaModel {
    static MODEL: OnceLock<TlaModel> = OnceLock::new();
    MODEL.get_or_init(|| TlaModel::load(&synod_config()).unwrap())
}

/// The text of a generated file below its header and `Content:` line.
pub fn body(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let header = lines
        .iter()
        .take_while(|l| **l == "//" || **l == "#" || l.starts_with("// ") || l.starts_with("# "))
        .count();
    let rest: Vec<&str> = lines[header..]
        .iter()
        .copied()
        .skip_while(|l| l.is_empty())
        .collect();
    rest.join("\n") + "\n"
}

/// Every file below `dir`, by its path from `dir`, with its body.
pub fn bodies(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in std::fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let text = std::fs::read_to_string(&path).unwrap();
                out.push((path.strip_prefix(dir).unwrap().to_path_buf(), body(&text)));
            }
        }
    }
    out.sort();
    out
}

/// Runs `gen` with `args` from the repository's root.
pub fn run_gen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gen"))
        .args(args)
        .current_dir(repo())
        .output()
        .unwrap()
}

/// Compiles the library `lib_rs` with `rustc` and `args` into `out_dir`.
pub fn rustc_lib(lib_rs: &Path, out_dir: &Path, args: &[&str]) -> Output {
    Command::new("rustc")
        .args(["--edition", "2021", "--crate-type", "lib", "--out-dir"])
        .arg(out_dir)
        .args(args)
        .arg(lib_rs)
        .output()
        .unwrap()
}

/// The standard error of `output`.
pub fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Generates the crate `name` of the node fixture `config`, from a copy of the node fixtures,
/// into a fresh folder, with `flags` before the crate's name; returns its `src/lib.rs`.
pub fn generate_node(config: &str, name: &str, flags: &[&str]) -> PathBuf {
    let (spec, out) = spec_scratch(&format!("gen_{name}"), &fixture("nodes"));
    let cfg = spec.join(config);
    let flag = format!("--folder_out_name={name}");
    let paths = [
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        out.to_str().unwrap(),
    ];
    let output = run_gen(&[flags, &[flag.as_str()], &paths[..]].concat());
    assert!(output.status.success(), "{config}: {}", stderr(&output));
    out.join(name).join("src/lib.rs")
}
