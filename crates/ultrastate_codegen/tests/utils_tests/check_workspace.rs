// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A workspace of the crates and check crates generated from the cluster fixtures or from a
//! specification folder, built with cargo, and runs of the check binaries. The workspace takes the
//! repository's lints and lock file and resolves `ultrastate_tla` and `ultrastate_sweep` by path;
//! it builds offline into a target folder of its own, kept between runs.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The repository's root.
pub fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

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

/// `output` succeeded, or the test fails with its standard error.
pub fn succeeded(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Generates with `gen` the crate `name` and its check crate from the cluster fixture
/// `config` into `dir`, with `flags` before the crate's name.
pub fn generate(dir: &Path, config: &str, name: &str, flags: &[&str]) {
    let fixtures = repo().join("crates/ultrastate_codegen/tests/fixtures/clusters");
    generate_from(dir, &fixtures, &fixtures.join(config), name, flags);
}

/// Generates with `gen` the crate `name` and its check crate from the specification folder
/// `spec` and the model configuration `config` into `dir`, with `flags` before the crate's name.
pub fn generate_from(dir: &Path, spec: &Path, config: &Path, name: &str, flags: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_gen"))
        .args(flags)
        .arg("--check_crate")
        .arg(format!("--folder_out_name={name}"))
        .arg(spec)
        .arg(config)
        .arg(dir)
        .output()
        .unwrap();
    succeeded(&output, "gen");
}

/// Writes the manifest of a workspace in `dir` whose members are the crates `names` and their
/// check crates, and the repository's lock file beside it.
pub fn write_workspace(dir: &Path, names: &[&str]) {
    let root = std::fs::read_to_string(repo().join("Cargo.toml")).unwrap();
    let lints = &root[root.find("[workspace.lints.rust]").unwrap()..root.find("[profile").unwrap()];
    let members: Vec<String> = names
        .iter()
        .flat_map(|n| [format!("\"{n}\""), format!("\"{n}_check\"")])
        .collect();
    let crates = repo().join("crates").canonicalize().unwrap();
    let manifest = format!(
        "[workspace]\nresolver = \"2\"\nmembers = [{}]\n\n[workspace.package]\nedition = \
         \"2021\"\nrust-version = \"1.90\"\nversion = \"0.1.0\"\n\n\
         [workspace.dependencies]\nultrastate_sweep = {{ path = \"{sweep}\" }}\nultrastate_tla = \
         {{ path = \"{tla}\" }}\n\n{lints}",
        members.join(", "),
        sweep = crates.join("ultrastate_sweep").display(),
        tla = crates.join("ultrastate_tla").display(),
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    let _bytes: u64 = std::fs::copy(repo().join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
}

/// The target folder of the fixture workspaces, kept between runs.
pub fn target() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("check_crates_target")
}

/// Builds the workspace in `dir`, offline, with debug assertions.
pub fn build(dir: &Path) {
    cargo_build(dir, &[]);
}

/// Builds the workspace in `dir`, offline, optimized.
pub fn build_release(dir: &Path) {
    cargo_build(dir, &["--release"]);
}

/// Builds the workspace in `dir`, offline, with `flags`.
fn cargo_build(dir: &Path, flags: &[&str]) {
    let output = Command::new(env!("CARGO"))
        .args(["build", "--offline", "--workspace"])
        .args(flags)
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target())
        .output()
        .unwrap();
    succeeded(&output, "cargo build");
}

/// The run of the check binary of the crate `name`, built by `build`, with `args`.
pub fn check(name: &str, args: &[&str]) -> Output {
    run_check("debug", name, args)
}

/// The run of the check binary of the crate `name`, built by `build_release`, with `args`.
pub fn check_release(name: &str, args: &[&str]) -> Output {
    run_check("release", name, args)
}

/// The run of the check binary of the crate `name` in the target folder's `profile` with `args`.
fn run_check(profile: &str, name: &str, args: &[&str]) -> Output {
    Command::new(target().join(profile).join(format!("{name}_check")))
        .args(args)
        .output()
        .unwrap()
}

/// The value of the report line `key: value` in `report`.
pub fn line<'r>(report: &'r str, key: &str) -> &'r str {
    report
        .lines()
        .find_map(|l| l.strip_prefix(key).and_then(|rest| rest.strip_prefix(": ")))
        .unwrap_or_else(|| panic!("no line {key} in\n{report}"))
}

/// The number on the report line `key: value` in `report`.
pub fn number(report: &str, key: &str) -> usize {
    line(report, key).parse().unwrap()
}
