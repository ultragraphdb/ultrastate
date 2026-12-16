// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A driver compiled against a cluster generated from a fixture, and the comparison of the
//! successors it prints with those `tla-rs` computes. `tla-rs` generates a step once for each
//! disjunct of the change guard that holds, so twice where the node changes and sends a new
//! message.

#[path = "spec_scratch.rs"]
mod spec_scratch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Arc;

use spec_scratch::spec_scratch;
use ultrastate_tla::{Oracle, Value, ValueKey};

/// The fixture `file` of the clusters.
pub fn fixture(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/clusters")
        .join(file)
}

/// `output` succeeded, or the test fails with its standard error.
fn succeeded(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The output of `driver` once the crate `name` is generated from the configuration `config` of
/// a copy of the cluster fixtures, laid out as `flags` say, and the crate and the driver are
/// compiled with debug assertions; and the crate's folder.
pub fn drive(config: &str, name: &str, driver: &str, flags: &[&str]) -> (String, PathBuf) {
    drive_planted(config, name, "", driver, flags)
}

/// As [`drive`], with the code `plant` added to the crate's root: the crate alone builds a value
/// outside its type.
pub fn drive_planted(
    config: &str,
    name: &str,
    plant: &str,
    driver: &str,
    flags: &[&str],
) -> (String, PathBuf) {
    let (spec, dir) = spec_scratch(&format!("cluster_{name}{}", flags.concat()), &fixture(""));
    let output = Command::new(env!("CARGO_BIN_EXE_gen"))
        .args(flags)
        .arg(format!("--folder_out_name={name}"))
        .arg(&spec)
        .arg(spec.join(config))
        .arg(&dir)
        .output()
        .unwrap();
    succeeded(&output, "gen");
    let lib = dir.join(name).join("src/lib.rs");
    let code = std::fs::read_to_string(&lib).unwrap();
    std::fs::write(&lib, code + plant).unwrap();
    let rustc = |args: &[&str], file: &Path| {
        Command::new("rustc")
            .args([
                "--edition",
                "2021",
                "-C",
                "debug-assertions=on",
                "-D",
                "warnings",
            ])
            .args(args)
            .arg("--out-dir")
            .arg(&dir)
            .arg(file)
            .output()
            .unwrap()
    };
    succeeded(
        &rustc(&["--crate-type", "lib", "--crate-name", name], &lib),
        "the crate",
    );
    let source = dir.join("driver.rs");
    std::fs::write(&source, driver).unwrap();
    let rlib = format!("{name}={}", dir.join(format!("lib{name}.rlib")).display());
    succeeded(&rustc(&["--extern", &rlib], &source), "the driver");
    let run = Command::new(dir.join("driver")).output().unwrap();
    succeeded(&run, "the driver's run");
    (String::from_utf8(run.stdout).unwrap(), dir.join(name))
}

/// The states a driver printed, by id, and each state's successors, each with the times
/// `tla-rs` generates it.
pub type Explored = (Vec<Arc<[Value]>>, Vec<Vec<(usize, usize)>>);

/// The key of `state`.
fn key(state: &[Value]) -> ValueKey {
    ValueKey::new(Value::tuple(state.to_vec())).unwrap()
}

/// How often each key occurs among `states`, each state counted as often as it says.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
fn counted<'a>(states: impl Iterator<Item = (&'a [Value], usize)>) -> HashMap<ValueKey, usize> {
    let mut counts = HashMap::new();
    for (state, times) in states {
        *counts.entry(key(state)).or_insert(0) += times;
    }
    counts
}

/// Holds the driver's states, the first its initial state, and the successors of each, each
/// with the times `tla-rs` generates it, to `tla-rs`: one initial state, the driver's first, no
/// two states equal, and each state's successors those `tla-rs` generates. Returns the number
/// of edges, and of those `tla-rs` generates twice.
#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
pub fn compare(
    oracle: &Oracle,
    states: &[Arc<[Value]>],
    edges: &[Vec<(usize, usize)>],
) -> (usize, usize) {
    let init = oracle.init_states().unwrap();
    assert_eq!(init.len(), 1);
    assert_eq!(key(&init[0]), key(&states[0]));
    let distinct = counted(states.iter().map(|s| (&s[..], 1)));
    assert_eq!(distinct.len(), states.len());
    let (mut total, mut doubled) = (0, 0);
    for (state, next) in states.iter().zip(edges) {
        let expected = oracle.successors(state).unwrap();
        let got = counted(next.iter().map(|(id, times)| (&states[*id][..], *times)));
        assert_eq!(
            got,
            counted(expected.iter().map(|s| (&s[..], 1))),
            "{state:?}"
        );
        total += next.len();
        doubled += next.iter().filter(|(_, times)| *times == 2).count();
    }
    (total, doubled)
}

/// The successor the driver printed as `E <from> <to> <both>`, `both` 1 where `tla-rs`
/// generates it twice, added to `edges`.
pub fn edge(edges: &mut [Vec<(usize, usize)>], from: &str, to: &str, both: &str) {
    let from: usize = from.parse().unwrap();
    let times = if both == "1" { 2 } else { 1 };
    edges[from].push((to.parse().unwrap(), times));
}
