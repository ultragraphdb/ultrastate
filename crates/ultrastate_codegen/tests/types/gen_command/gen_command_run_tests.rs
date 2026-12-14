// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen` runs the obligations before it writes a crate, as a process: each run loads its own
//! model.

use crate::utils_tests::{
    assert_code_contains, fixture, generate_node, run_gen, spec_scratch, stderr,
};

/// The obligations run before anything is written; with `--skip_obligations` the crate is
/// written and its header says they were not checked.
#[test]
fn refuses_a_model_whose_obligations_fail_unless_told_to_skip_them() {
    let (spec, dir) = spec_scratch("gen_unchecked", &fixture("nodes"));
    let cfg = spec.join("Unchecked.cfg");
    let paths = [
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        dir.to_str().unwrap(),
    ];
    let refused = run_gen(&[&["--folder_out_name=unchecked"][..], &paths[..]].concat());
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains(
            "gen: an obligation fails: Unchecked.tla:10:20: the arm Set: the next node leaves \
             Node: its field n is 4"
        ),
        "{}",
        stderr(&refused)
    );
    assert!(!dir.join("unchecked").exists());
    let flags = ["--skip_obligations", "--folder_out_name=unchecked"];
    let output = run_gen(&[&flags[..], &paths[..]].concat());
    assert!(output.status.success(), "{}", stderr(&output));
    let lib = std::fs::read_to_string(dir.join("unchecked/src/lib.rs")).unwrap();
    assert!(lib.contains(
        "\n// Obligations: not checked, budget 200000000\n// Command:    gen --skip_obligations "
    ));
}

#[test]
fn records_that_the_obligations_were_checked() {
    let lib = std::fs::read_to_string(generate_node("Plain.cfg", "plain_checked", &[])).unwrap();
    assert!(lib.contains(
        "\n// Obligations: checked, budget 200000000\n// Command:    gen --folder_out_name="
    ));
}

/// The budget bounds the evaluations of each check: Plain's arm `Set` needs 100,001.
#[test]
fn checks_the_obligations_within_the_budget_and_records_it() {
    let flags = ["--obligation_budget=100001"];
    let lib = std::fs::read_to_string(generate_node("Plain.cfg", "plain_budget", &flags)).unwrap();
    assert!(lib.contains(
        "\n// Obligations: checked, budget 100001\n// Command:    gen --obligation_budget=100001 "
    ));
    let (spec, dir) = spec_scratch("gen_plain_over_budget", &fixture("nodes"));
    let cfg = spec.join("Plain.cfg");
    let args = [
        "--obligation_budget=100000",
        "--folder_out_name=plain",
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        dir.to_str().unwrap(),
    ];
    let refused = run_gen(&args);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused)
            .contains("the arm Set needs 100001 evaluations jointly; the budget is 100000"),
        "{}",
        stderr(&refused)
    );
    assert!(!dir.join("plain").exists());
}

/// The configuration replaces NodeOut, an outbox of two messages, by the empty set: the crate's
/// outbox holds two, and the obligations refuse a step that sends three.
#[test]
fn types_the_outbox_from_node_out_as_the_specification_writes_it() {
    let lib = std::fs::read_to_string(generate_node("Replaced.cfg", "replaced", &[])).unwrap();
    assert_code_contains(&lib, "pub struct MessageSeq2 {");
    assert_code_contains(&lib, "pub fn out(&self) -> MessageSeq2 {");
    let (spec, dir) = spec_scratch("gen_replaced_over", &fixture("nodes"));
    let cfg = spec.join("ReplacedOver.cfg");
    let args = [
        "--folder_out_name=replaced_over",
        spec.to_str().unwrap(),
        cfg.to_str().unwrap(),
        dir.to_str().unwrap(),
    ];
    let refused = run_gen(&args);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused)
            .contains("ReplacedOver.tla:15:8: the arm Three: 3 messages sent; the outbox holds 2"),
        "{}",
        stderr(&refused)
    );
}
