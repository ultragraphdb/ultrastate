// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust unit tests for `ClusterGate::self_test_{covering,states,cluster}`.

use std::path::{Path, PathBuf};

use ultrastate_receipts::{ClusterCaseKind, ClusterGate, CLUSTER, CLUSTER_CASES};

use crate::utils_tests::processes::program;
use crate::utils_tests::toy_cluster_gate::{
    COUNTER_PRINT_CLUSTER, DEFAULT_STATES_1_V, DEFAULT_STATES_TXT, DEFAULT_SWEEP_TXT,
    PAXOS_MULTI_PRINT_CLUSTER,
};
use crate::utils_tests::Scratch;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn accepts_rocq(print_cluster: &Path) -> String {
    format!(
        "#!/bin/sh
case \"$1\" in
--version) echo 'The Rocq Prover, version 9.3.1' ;;
dep)
    shift
    while [ $# -gt 0 ]; do
        case \"$1\" in
            -Q) shift 3 ;;
            *) echo \"${{1%.v}}.vo ${{1%.v}}.glob: $1\"; shift ;;
        esac
    done ;;
*)
    for file; do :; done
    : > \"${{file%.v}}.vo\"
    case \"$file\" in
    */print_cluster.v) cat '{pc}' ;;
    *) echo 'Closed under the global context' ;;
    esac ;;
esac
",
        pc = print_cluster.display()
    )
}

fn copy_dir_all(src: &Path, dst: &Path) {
    for entry in std::fs::read_dir(src).unwrap() {
        let p = entry.unwrap().path();
        let target = dst.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir_all(&p, &target);
        } else {
            std::fs::create_dir_all(dst).unwrap();
            let _c = std::fs::copy(&p, &target).unwrap();
        }
    }
}

#[test]
fn a_cluster_gate_that_accepts_everything_fails_and_names_each_case() {
    let scratch = Scratch::new();
    let root = repo_root();
    let pc = scratch.put("fake/pc.out", PAXOS_MULTI_PRINT_CLUSTER);
    let rocq = program(&scratch, "bin/rocq", &accepts_rocq(&pc));
    let gate = ClusterGate::new(&root)
        .with_build(scratch.root().join("build"))
        .with_rocq(&rocq);

    let mut cov_out = Vec::new();
    let cov_status = gate.self_test_covering(&mut cov_out).unwrap();
    let cov_report = String::from_utf8(cov_out).unwrap();
    assert_eq!(cov_status, 1, "{cov_report}");
    assert!(
        cov_report.contains("self-test: proved: paxos_single\n"),
        "{cov_report}"
    );
    for case in CLUSTER_CASES
        .iter()
        .filter(|c| c.kind() == ClusterCaseKind::Covering)
    {
        let refused = matches!(case.name(), "missing-still-line" | "still-from-invariant");
        let marker = if refused {
            format!("self-test: refused: {}: ", case.name())
        } else {
            format!(
                "self-test failed: {} did not end as `{} {}`:\n",
                case.name(),
                case.claim(),
                case.expected()
            )
        };
        assert!(
            cov_report.contains(&marker),
            "{}: {cov_report}",
            case.name()
        );
    }

    let mut st_out = Vec::new();
    let st_status = gate.self_test_states(&mut st_out).unwrap();
    let st_report = String::from_utf8(st_out).unwrap();
    assert_eq!(st_status, 1, "{st_report}");
    let pre_rocq = [
        "extra-states-file",
        "missing-states-file",
        "states-txt-count-mismatch",
        "sweep-count-mismatch",
        "violated-property",
    ];
    for case in CLUSTER_CASES
        .iter()
        .filter(|c| c.kind() == ClusterCaseKind::States)
    {
        let marker = if pre_rocq.contains(&case.name()) {
            format!("self-test: refused: {}: ", case.name())
        } else {
            format!(
                "self-test failed: {} did not end as `{} {}`:\n",
                case.name(),
                case.claim(),
                case.expected()
            )
        };
        assert!(st_report.contains(&marker), "{}: {st_report}", case.name());
    }
}

#[test]
fn the_cluster_list_fixtures_and_gate_hold_the_same_cases() {
    let scratch = Scratch::new();
    let _root = repo_root();
    let _v = scratch.put("rocq-version", "9.3.1\n");
    let _lib = scratch.put("rocq/lib/Lib.v", "(* lib *)\n");
    let _step = scratch.put("rocq/step/Step.v", "(* step *)\n");
    let _cl = scratch.put("rocq/cluster/Covering.v", "(* cluster *)\n");
    let drifted = "\
admitted-covering-lemma\tConsistent_covered open\tfirst
admitted-covering-lemma\tConsistent_covered open\tdup
missing-still-line\tStill open\twrong outcome
bogus-case\tCovers refused\tunknown
";
    let _list = scratch.put(CLUSTER, drifted);
    let _extra = scratch.put(
        "conformance/fixtures/cluster/extra-dir/fixture.txt",
        "base paxos_single\n",
    );
    let pc = scratch.put("fake/pc.out", COUNTER_PRINT_CLUSTER);
    let rocq = program(&scratch, "bin/rocq", &accepts_rocq(&pc));
    let mut out = Vec::new();
    let status = ClusterGate::new(scratch.root())
        .with_build(scratch.root().join("build"))
        .with_rocq(&rocq)
        .with_expected_refused(drifted)
        .self_test_covering(&mut out)
        .unwrap();
    let report = String::from_utf8(out).unwrap();
    assert_eq!(status, 1, "{report}");
    for needle in [
        "lists admitted-covering-lemma more than once",
        "is not sorted alphabetically at bogus-case",
        "lists bogus-case, which the gate does not run",
        "lists missing-still-line as `Still open`, the gate wants `Still refused`",
        "does not list wrong-property-truth",
        "conformance/fixtures/cluster/paxos_single is missing",
        "conformance/fixtures/cluster/extra-dir is no case of the gate",
    ] {
        assert!(report.contains(needle), "missing `{needle}` in:\n{report}");
    }

    let malformed = "only-two\trefused\n";
    let _bad = scratch.put(CLUSTER, malformed);
    let err = ClusterGate::new(scratch.root())
        .with_build(scratch.root().join("build-bad"))
        .with_rocq(&rocq)
        .with_expected_refused(malformed)
        .self_test_covering(&mut Vec::new())
        .unwrap_err()
        .to_string();
    assert!(err.contains("is no line of three fields"), "{err}");
}

fn put_stale_receipts(scratch: &Scratch, base: &str) {
    for rec in ["rocq.receipt.md", "core.receipt.md", "cluster.receipt.md"] {
        let _r = scratch.put(
            &format!("conformance/fixtures/cluster/{base}/rocq/{rec}"),
            "stale\n",
        );
    }
}

fn assert_receipts_stripped(scratch: &Scratch, base: &str) {
    let staged = scratch
        .root()
        .join(format!("build/cluster-self-test/root/{base}/fixture/rocq"));
    for rec in ["rocq.receipt.md", "core.receipt.md", "cluster.receipt.md"] {
        assert!(!staged.join(rec).exists(), "{rec} was not stripped");
    }
}

#[test]
fn cluster_self_test_strips_preexisting_receipts() {
    let scratch = Scratch::new();
    let root = repo_root();
    let _v = scratch.put("rocq-version", "9.3.1\n");
    let _lib = scratch.put("rocq/lib/Lib.v", "(* lib *)\n");
    let _step = scratch.put("rocq/step/Step.v", "(* step *)\n");
    let _cl = scratch.put("rocq/cluster/Covering.v", "(* cluster *)\n");
    let list_text = std::fs::read_to_string(root.join(CLUSTER)).unwrap();
    let _list = scratch.put(CLUSTER, &list_text);
    for base in ["states-paxos_single", "paxos_single"] {
        copy_dir_all(
            &root.join(format!("conformance/fixtures/cluster/{base}")),
            &scratch
                .root()
                .join(format!("conformance/fixtures/cluster/{base}")),
        );
        put_stale_receipts(&scratch, base);
    }
    copy_dir_all(
        &root.join("examples/paxos/paxos_single/rocq"),
        &scratch.root().join("examples/paxos/paxos_single/rocq"),
    );
    let _s1 = scratch.put(
        "conformance/fixtures/cluster/states-paxos_single/states/States_1.v",
        DEFAULT_STATES_1_V,
    );
    let _st = scratch.put(
        "conformance/fixtures/cluster/states-paxos_single/states/states.txt",
        DEFAULT_STATES_TXT,
    );
    let _sw = scratch.put(
        "conformance/fixtures/cluster/states-paxos_single/states/sweep.txt",
        DEFAULT_SWEEP_TXT,
    );
    let pc = scratch.put("fake/pc.out", COUNTER_PRINT_CLUSTER);
    let rocq = program(&scratch, "bin/rocq", &accepts_rocq(&pc));
    let gate = ClusterGate::new(scratch.root())
        .with_build(scratch.root().join("build"))
        .with_rocq(&rocq);
    let _status = gate.self_test_states(&mut Vec::new()).unwrap();
    assert_receipts_stripped(&scratch, "states-paxos_single");
    let _cov_status = gate.self_test_covering(&mut Vec::new()).unwrap();
    assert_receipts_stripped(&scratch, "paxos_single");
}
