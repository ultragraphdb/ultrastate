// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 d3d1906bbf0355948f03f5d8a084fb43e6b788a976da77a6ac451edddb7110b6

//! What a receipt reads besides the checks: the headers of the generated crates, the SHA-256
//! of a text, and numbers grouped by thousands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// Each distinct value of the header line `key:` in the generated files of the crate folders
/// `crates` (`Cargo.toml` and every file below `src/` and `tests/`), with the files that carry
/// it, in the order of the values.
#[must_use]
pub fn header_values(crates: &[PathBuf], key: &str) -> Vec<(String, usize)> {
    let mut values: BTreeMap<String, usize> = BTreeMap::new();
    for file in crates.iter().flat_map(|dir| crate_files(dir)) {
        if let Some(value) = header_value(&file, key) {
            *values.entry(value).or_default() += 1;
        }
    }
    values.into_iter().collect()
}

/// The value of the header line `Content:` of each generated file of the crate folders
/// `crates`, in path order.
#[must_use]
pub fn content_values(crates: &[PathBuf]) -> Vec<String> {
    (crates.iter())
        .flat_map(|dir| crate_files(dir))
        .filter_map(|file| header_value(&file, "Content"))
        .collect()
}

/// The value of the header line `key:` of the file `file`, if its header has one.
fn header_value(file: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let prefix = format!("{key}:");
    text.lines()
        .take_while(|l| l.starts_with("//") || l.starts_with('#'))
        .map(|l| l.trim_start_matches(['/', '#', ' ']))
        .find_map(|l| l.strip_prefix(&prefix))
        .map(|value| value.trim().to_owned())
}

/// The crate folder's `Cargo.toml` and every file below its `src/` and `tests/`, in path order.
fn crate_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = vec![dir.join("Cargo.toml")];
    for folder in ["src", "tests"] {
        below(&dir.join(folder), &mut files);
    }
    files.sort();
    files
}

/// Collects the files below `path`.
fn below(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_dir() {
        for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
            below(&entry.path(), out);
        }
    } else if path.is_file() {
        out.push(path.to_path_buf());
    }
}

/// The SHA-256 of `bytes`, in hexadecimal.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The number `n` with its digits grouped by thousands: `3,085,868`.
#[must_use]
pub fn thousands<N: ToString + Copy>(n: N) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}
