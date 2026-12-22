// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Rocq run under a cap of memory and time.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ultrastate_receipts::{Caps, Job, Runner};

/// The library in the order its files import each other.
const LIBRARY: [&str; 7] = [
    "Ranges",
    "Majority",
    "Update",
    "Tactic",
    "Finite",
    "Cluster",
    "Sequences",
];

/// Whether `rocq` runs; prints why a test is skipped where it does not.
pub fn has_rocq(test: &str) -> bool {
    let runs = Command::new("rocq")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if !runs {
        eprintln!("{test}: skipped, as `rocq` is not installed");
    }
    runs
}

/// How compiling the files of a folder ended: the file Rocq refused, if one was, and what Rocq
/// printed.
#[derive(Debug)]
pub struct Compiled {
    pub refused: Option<String>,
    pub output: String,
}

/// Compiles, in each folder of `folders` and in order, the files that it names, until Rocq
/// refuses one; the library is the one compiled in `lib`. Four folders at a time, each under
/// 4 GB and 300 s.
pub fn compile(
    lib: &Path,
    folders: Vec<(String, PathBuf, Vec<String>)>,
) -> BTreeMap<String, Compiled> {
    let lib = lib.display().to_string();
    let jobs = folders.into_iter().map(|(name, folder, files)| {
        let script = format!(
            "for f in {}; do rocq compile -Q '{lib}' UltraState -Q . Proof \"$f\" || \
             {{ echo \"refused: $f\"; exit 1; }}; done",
            files.join(" ")
        );
        (name, Job::new("sh", folder).args(["-c", &script]))
    });
    let mut compiled = BTreeMap::new();
    let runner = Runner::new(4, Caps::new(4096, Duration::from_secs(300)));
    runner
        .run(jobs.collect(), |name, report| {
            let output = String::from_utf8_lossy(report.output()).into_owned();
            let refused = output
                .lines()
                .find_map(|line| line.strip_prefix("refused: "))
                .map(str::to_owned);
            assert!(report.succeeded() || refused.is_some(), "{name}: {output}");
            let _old = compiled.insert(name, Compiled { refused, output });
            Ok(Vec::new())
        })
        .unwrap();
    compiled
}

/// The library of the repository, copied into `scratch/lib` and compiled there.
pub fn compiled_library(scratch: &Path) -> PathBuf {
    let lib = scratch.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../rocq/lib");
    let files: Vec<String> = LIBRARY.iter().map(|name| format!("{name}.v")).collect();
    for file in &files {
        let _bytes = std::fs::copy(source.join(file), lib.join(file)).unwrap();
    }
    let script = format!(
        "for f in {}; do rocq compile -Q . UltraState \"$f\" || exit 1; done",
        files.join(" ")
    );
    let runner = Runner::new(1, Caps::new(4096, Duration::from_secs(300)));
    let job = Job::new("sh", lib.clone()).args(["-c", &script]);
    runner
        .run(vec![((), job)], |(), report| {
            let output = String::from_utf8_lossy(report.output()).into_owned();
            assert!(report.succeeded(), "the library: {output}");
            Ok(Vec::new())
        })
        .unwrap();
    lib
}
