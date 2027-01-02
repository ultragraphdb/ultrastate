// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//! The self-test on the fixtures of this repository, with a stand-in for Rocq: what it says of a
//! gate that lacks a check. With Rocq itself it runs in the workflow of the Rocq proofs.

use std::path::{Path, PathBuf};

use ultrastate_receipts::{RocqGate, CASES};

use crate::utils_tests::processes::program;
use crate::utils_tests::Scratch;

fn repository() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    root.canonicalize().unwrap()
}

/// A Rocq that accepts every file and lists no requirement.
const ACCEPTS: &str = r#"#!/bin/sh
case "$1" in
--version) echo 'The Rocq Prover, version 9.3.1' ;;
dep)
    shift 10
    for file; do echo "${file%.v}.vo ${file%.v}.glob: $file"; done ;;
*)
    for file; do :; done
    : > "${file%.v}.vo"
    echo 'Closed under the global context'
    case "$file" in
    */Of_cases_*) echo '     = 1' ;;
    */Of_Spec.v) echo 'Record State : Type := mkState { server : Proof.Spec.Node; grants : Proof.Spec.Grant -> Prop }.' ;;
    esac ;;
esac
"#;

/// The exit status and the report of the self-test on the checkout at `root`, by [`ACCEPTS`].
fn self_test(root: &Path, scratch: &Scratch) -> (u8, String) {
    let gate = RocqGate::new(root)
        .with_build(scratch.root().join("build"))
        .with_rocq(program(scratch, "bin/rocq", ACCEPTS));
    let mut out = Vec::new();
    let status = gate.self_test(&mut out).unwrap();
    (status, String::from_utf8(out).unwrap())
}

#[test]
fn a_gate_that_accepts_everything_fails_and_names_each_case() {
    let scratch = Scratch::new();
    let (status, report) = self_test(&repository(), &scratch);
    assert_eq!(status, 1);
    for base in ["lease", "counter", "timers"] {
        assert!(
            report.contains(&format!("self-test: proved: {base}\n")),
            "{report}"
        );
    }
    // These the gate refuses before it asks Rocq.
    let unasked = [
        "older-cases",
        "no-witness",
        "comparison-left-out",
        "two-files-of-one-name",
    ];
    for case in CASES {
        let name = case.name();
        let refused = report.contains(&format!("self-test: refused: {name}: "));
        assert_eq!(refused, unasked.contains(&name), "{name}\n{report}");
        let failed = format!(
            "self-test failed: {name} did not end as `{} {}`:\n",
            case.claim(),
            case.expected()
        );
        assert_eq!(report.contains(&failed), !refused, "{name}\n{report}");
    }
}

#[test]
fn the_list_the_fixtures_and_the_gate_hold_the_same_cases() {
    let scratch = Scratch::new();
    let root = repository();
    let fixtures = root.join("conformance/fixtures/rocq");
    for file in ["rocq-version", "Cargo.toml", "conformance/refused/rocq.txt"] {
        let _file = scratch.put(file, &std::fs::read_to_string(root.join(file)).unwrap());
    }
    let _library = scratch.put("rocq/lib/Cluster.v", "\n");
    // The fixtures without an error, and one that is no case.
    for base in ["lease", "counter", "timers"] {
        copy(
            &fixtures.join(base),
            &scratch,
            &format!("conformance/fixtures/rocq/{base}"),
        );
    }
    let _other = scratch.put("conformance/fixtures/rocq/other/Spec.v", "\n");
    let (status, report) = self_test(scratch.root(), &scratch);
    assert_eq!(status, 1);
    for case in CASES {
        let missing = format!(
            "self-test failed: conformance/fixtures/rocq has no {}\n",
            case.name()
        );
        assert!(report.contains(&missing), "{report}");
    }
    assert!(report
        .contains("self-test failed: conformance/fixtures/rocq/other is no case of the gate\n"));
    assert_eq!(
        report.matches("self-test failed: ").count(),
        CASES.len() + 1,
        "{report}"
    );
}

#[test]
fn rocq_self_test_strips_preexisting_receipts_in_fixture_base() {
    let scratch = Scratch::new();
    let root = repository();
    for file in ["rocq-version", "Cargo.toml", "conformance/refused/rocq.txt"] {
        let _file = scratch.put(file, &std::fs::read_to_string(root.join(file)).unwrap());
    }
    let _library = scratch.put("rocq/lib/Cluster.v", "\n");
    for base in ["lease", "counter", "timers"] {
        copy(
            &root.join("conformance/fixtures/rocq").join(base),
            &scratch,
            &format!("conformance/fixtures/rocq/{base}"),
        );
    }
    let _old_rocq = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/rocq.receipt.md",
        "stale rocq receipt\n",
    );
    let _old_core = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/core.receipt.md",
        "stale core receipt\n",
    );
    let _old_cluster = scratch.put(
        "conformance/fixtures/rocq/lease/rocq/cluster.receipt.md",
        "stale cluster receipt\n",
    );
    let (_status, report) = self_test(scratch.root(), &scratch);
    assert!(
        report.contains("self-test: proved: lease\n"),
        "expected preexisting receipts to be stripped:\n{report}"
    );
    for name in ["core.receipt.md", "cluster.receipt.md"] {
        let staged = scratch
            .root()
            .join("build/self-test/root/lease/proof/rocq")
            .join(name);
        assert!(!staged.exists(), "expected staged {name} to be stripped");
    }
    for (name, want) in [
        ("rocq.receipt.md", "stale rocq receipt\n"),
        ("core.receipt.md", "stale core receipt\n"),
        ("cluster.receipt.md", "stale cluster receipt\n"),
    ] {
        let orig = scratch
            .root()
            .join("conformance/fixtures/rocq/lease/rocq")
            .join(name);
        assert_eq!(std::fs::read_to_string(orig).unwrap(), want);
    }
}

fn copy(from: &Path, scratch: &Scratch, to: &str) {
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let to = format!("{to}/{}", path.file_name().unwrap().to_str().unwrap());
        if path.is_dir() {
            copy(&path, scratch, &to);
        } else {
            let _file = scratch.put(&to, &std::fs::read_to_string(&path).unwrap());
        }
    }
}
