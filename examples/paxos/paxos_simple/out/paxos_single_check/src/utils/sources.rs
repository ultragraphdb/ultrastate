// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 08:01:31 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 98f72e72df93, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 49959bf48f01f8d0a24f7d6d33ba9d4e7a99e96e10c07b7c98497be98c62f648

//! What a receipt reads besides the checks: the headers of the generated crates, the SHA-256 of
//! a text, paths relative to the receipt, and numbers grouped by thousands.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

/// Each distinct value of the header line `key:` in the generated files of the crate folders
/// `crates` (`Cargo.toml` and every file below `src/` and `tests/`), with the files that carry
/// it, in the order of the values.
#[must_use]
pub fn header_values(crates: &[PathBuf], key: &str) -> Vec<(String, usize)> {
    let mut values: BTreeMap<String, usize> = BTreeMap::new();
    for file in crates.iter().flat_map(|dir| crate_files(dir)) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let header = text
            .lines()
            .take_while(|l| l.starts_with("//") || l.starts_with('#'));
        let prefix = format!("{key}:");
        let value = header
            .map(|l| l.trim_start_matches(['/', '#', ' ']))
            .find_map(|l| l.strip_prefix(&prefix));
        if let Some(value) = value {
            *values.entry(value.trim().to_owned()).or_default() += 1;
        }
    }
    values.into_iter().collect()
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

/// The path from the folder `from` to `to`, with `/` between its parts; `to` as given when
/// either cannot be resolved.
#[must_use]
pub fn relative(from: &Path, to: &Path) -> String {
    let (Ok(from), Ok(to)) = (from.canonicalize(), to.canonicalize()) else {
        return to.display().to_string();
    };
    let (from, to): (Vec<Component<'_>>, Vec<Component<'_>>) =
        (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let up = from.len().saturating_sub(shared);
    let down = to
        .iter()
        .skip(shared)
        .map(|c| c.as_os_str().to_string_lossy());
    let parts: Vec<String> = std::iter::repeat_n("..".to_owned(), up)
        .chain(down.map(|part| part.into_owned()))
        .collect();
    parts.join("/")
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
