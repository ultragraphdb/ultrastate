// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_receipts::Targets;

use crate::utils_tests::toy_checkout::RECORD;
use crate::utils_tests::toy_rocq::{COUNTER_RECORD, ROCQ_RECORD};
use crate::utils_tests::{python_fixture, ToyRocq};

#[test]
fn proofs_without_a_record_leave_the_report_as_it_was() {
    let toy = ToyRocq::inputs();
    assert_eq!(toy.run("check"), (python_fixture("check.txt"), 0));
    assert_eq!(toy.run("stale --targets rocq").0, "[]\n");
}

#[test]
fn the_report_of_current_records() {
    let toy = ToyRocq::new();
    let (out, status) = toy.run("check");
    assert_eq!(status, 0, "{out}");
    let wanted = format!(
        "current    {COUNTER_RECORD}\n           proved: the theorem `safety`, 1 lemma; the specification is \
         the Rocq text, no TLA+ was compared\ncurrent    {ROCQ_RECORD}\n           proved: the theorem \
         `safety`, 2 lemmas; the translation agrees with the TLA+ specification on 1203 cases\n\n"
    );
    assert!(out.contains(&wanted), "{out}");
    assert_eq!(toy.run("stale --targets rocq").0, "[]\n");
    assert_eq!(toy.run(&format!("status {ROCQ_RECORD}")).0, "current\n");
}

#[test]
fn a_stale_record_fails_the_check_and_is_a_target() {
    let toy = ToyRocq::new();
    toy.checkout
        .append("examples/toy/rocq/out/inv/B.v", "changed\n");
    let (out, status) = toy.run("check");
    assert_eq!(status, 1);
    assert!(
        out.contains(&format!(
            "stale      {ROCQ_RECORD}\n           Proof `out/inv/B.v` differs: "
        )),
        "{out}"
    );
    assert!(out.contains("2 of its 4 claims are still known\n           check the proof again: make check-rocq-proofs\n"));
    assert!(out.contains(&format!(
        "  {ROCQ_RECORD} is stale: make check-rocq-proofs\n"
    )));
    assert!(out.contains("check-receipts failed (1):"), "{out}");
    let entry = format!(
        "[{{\"name\": \"toy\", \"target\": \"check-rocq-proofs\", \"file\": \"{ROCQ_RECORD}\"}}]"
    );
    let opened = toy.checkout.open();
    assert_eq!(opened.targets(Targets::Rocq).unwrap(), entry);
    for which in [Targets::Stale, Targets::Proofs] {
        assert_eq!(opened.targets(which).unwrap(), "[]");
    }
    assert!(toy
        .run(&format!("status {ROCQ_RECORD}"))
        .0
        .starts_with("stale\n"));
}

#[test]
fn an_edited_record_fails_the_check() {
    let toy = ToyRocq::new();
    toy.checkout.edit(COUNTER_RECORD);
    let (out, status) = toy.run("check");
    assert_eq!(status, 1);
    assert!(
        out.contains(&format!("  {COUNTER_RECORD} is edited: make ")),
        "{out}"
    );
}

#[test]
fn the_lists_of_refused_errors_are_apart() {
    let toy = ToyRocq::new();
    toy.checkout
        .append("conformance/refused/rocq.txt", "another\terror\n");
    let (out, _) = toy.run("check");
    assert!(out.contains(&format!("stale      {ROCQ_RECORD}\n")));
    assert!(out.contains(&format!("stale      {COUNTER_RECORD}\n")));
    assert!(out.contains(&format!("current    {RECORD}\n")));
}

#[test]
fn a_root_without_a_library_and_the_one_that_is_named() {
    let toy = ToyRocq::new();
    let root = toy.checkout.root();
    std::fs::rename(root.join("rocq/lib"), root.join("shared")).unwrap();
    let (out, status) = toy.run("check");
    assert_eq!(status, 1);
    let why = format!(
        "no shared Rocq library: {} is no folder, and no --library names one",
        root.join("rocq/lib").display()
    );
    assert_eq!(out.matches(&why).count(), 2, "{out}");
    assert_eq!(
        toy.run(&format!("status {ROCQ_RECORD}")).0,
        format!("stale\n{why}\n")
    );
    assert_eq!(toy.run("check --library shared").1, 0);
    assert_eq!(toy.run("stale --targets rocq --library shared").0, "[]\n");
    assert_eq!(
        toy.run(&format!("status {ROCQ_RECORD} --library shared")).0,
        "current\n"
    );
    let (missing, _) = toy.run("check --library none");
    let none = root.join("none");
    assert!(missing.contains(&format!(
        "no shared Rocq library: {} is no folder\n",
        none.display()
    )));
}

#[test]
fn a_rocq_record_in_another_folder_is_in_no_list() {
    let toy = ToyRocq::new();
    let _file = toy
        .checkout
        .put("examples/toy/other/rocq.receipt.md", "text\n");
    let problems = toy.checkout.open().list_problems().unwrap();
    assert_eq!(
        problems,
        ["examples/toy/other/rocq.receipt.md is not in conformance/receipts.tsv"]
    );
}
