// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 02:36:13 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla (ultrastate 8ff7e12dc89a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 a18ae0bd858bd620ce7938fafb8fa42fb03420e7d0bc03ac01ad7c9f4db0c6d9

//! What a receipt reads besides the checks: the headers of the generated crates, the reference
//! files, the repository's commit, the SHA-256 of a text, paths relative to the receipt, and
//! numbers grouped by thousands.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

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

/// The files below the folder `paper` that git tracks, in path order, each with the SHA-256 of
/// its bytes. Where git lists none, every file in the folder whose name does not start with a
/// dot.
#[must_use]
pub fn reference_files(paper: &Path) -> Vec<(PathBuf, String)> {
    let listed = Command::new("git")
        .args(["ls-files", "-z", "--", "."])
        .current_dir(paper)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    let mut files: Vec<PathBuf> = listed
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(|name| paper.join(name))
        .collect();
    if files.is_empty() {
        files = std::fs::read_dir(paper)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
            .map(|entry| entry.path())
            .filter(|path| path.is_file())
            .collect();
    }
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let digest = sha256(&std::fs::read(&path).unwrap_or_default());
            (path, digest)
        })
        .collect()
}

/// The repository's commit at the folder `dir`, abbreviated to 12 digits, marked when a file
/// below one of `dirs` differs from it; `unknown` when git cannot tell.
#[must_use]
pub fn commit(dir: &Path, dirs: &[PathBuf]) -> String {
    let git = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    };
    let Some(head) = git(&["rev-parse", "--short=12", "HEAD"]) else {
        return "unknown".to_owned();
    };
    let mut status = vec![
        "status".to_owned(),
        "--porcelain".to_owned(),
        "--".to_owned(),
    ];
    status.extend(dirs.iter().map(|d| d.display().to_string()));
    let status: Vec<&str> = status.iter().map(String::as_str).collect();
    match git(&status) {
        Some(changes) if changes.is_empty() => head,
        Some(_) => format!("{head}, with uncommitted changes"),
        None => format!("{head}, uncommitted changes unknown"),
    }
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
