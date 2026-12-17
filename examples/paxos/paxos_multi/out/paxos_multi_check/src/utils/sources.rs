// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:52:18 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     cca3046d43cf (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 430b2b0bb367978ecbed18b84f27976ac892f6e4592279de972293320f57c47e

//! What a receipt reads besides the checks: the headers and the code of the generated crates, the
//! SHA-256 of a text, and numbers grouped by thousands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

/// The SHA-256 of the list of the errors the checks refuse, `conformance/refused/checks.txt` of
/// ultrastate, as the generator held it.
pub(crate) const REFUSED_SHA256: &str =
    "fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147";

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
pub(crate) fn crate_files(dir: &Path) -> Vec<PathBuf> {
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

/// The code of the generated file `text` below its header, which is the leading comment lines and
/// the blank lines after them.
pub(crate) fn code(text: &str) -> String {
    let comment =
        |l: &&str| matches!(*l, "//" | "#") || l.starts_with("// ") || l.starts_with("# ");
    let body: Vec<&str> = text
        .lines()
        .skip_while(comment)
        .skip_while(|l| l.is_empty())
        .collect();
    body.join("\n") + "\n"
}

/// The SHA-256 of one line `<sha256>  <path>` for each path and SHA-256 of `files`, in the order of
/// the paths.
pub(crate) fn digest(files: &BTreeMap<String, String>) -> String {
    let lines: String = files
        .iter()
        .map(|(path, hash)| format!("{hash}  {path}\n"))
        .collect();
    sha256(lines.as_bytes())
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
