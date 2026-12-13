// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen` as a process: each run loads its own model.

use crate::utils_tests::{body, fixture, run_gen, scratch};

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn refuses_a_wrong_command_line() {
    let output = run_gen(&["only-one-path"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("1 paths given, 3 expected"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn writes_one_file_for_a_path_that_is_not_a_folder() {
    let dir = scratch("gen_one_file");
    let out = dir.join("constructs.rs");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    let output = run_gen(&[
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("(Int = i8, Set = u8)"),
        "{}",
        stderr(&output)
    );
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.starts_with("// GENERATED CODE. DO NOT EDIT"));
    assert!(text.contains("// Model:      K = 2, Strict = FALSE\n"));
    assert!(
        body(&text)
            .starts_with("//! The node: types, `step` and `init_node` from Constructs.tla.\n")
    );
}

#[test]
fn multiple_files_need_a_folder() {
    let dir = scratch("gen_multiple_needs_folder");
    let out = dir.join("missing");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    let output = run_gen(&[
        "--multiple_out_files",
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--multiple_out_files writes a crate"));
}

#[test]
fn a_crate_needs_its_name() {
    let dir = scratch("gen_crate_needs_name");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    let output = run_gen(&[
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        dir.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--folder_out_name=<name>"));
}

#[test]
fn writes_and_publishes_a_crate() {
    let dir = scratch("gen_crate");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    let args = [
        "--multiple_out_files",
        "--folder_out_name=constructs",
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        dir.to_str().unwrap(),
    ];
    let first = run_gen(&args);
    assert!(first.status.success(), "{}", stderr(&first));
    assert!(
        stderr(&first).contains(" written, 0 unchanged, 0 removed"),
        "{}",
        stderr(&first)
    );
    assert!(dir.join("constructs/src/lib.rs").exists());
    assert!(dir.join("constructs/src/step/mod.rs").exists());
    assert!(!dir.join("constructs/.staging").exists());
    let second = run_gen(&args);
    assert!(
        stderr(&second).contains(": 0 written, "),
        "{}",
        stderr(&second)
    );
}

/// Each refusal fixture, the message `gen` must stop with.
const REFUSALS: [(&str, &str); 8] = [
    (
        "Overflow.cfg",
        "Overflow.tla:7:30: `i32::from(e_l) * i32::from(e_l)` may take values outside i32",
    ),
    (
        "ZeroDivisor.cfg",
        "ZeroDivisor.tla:6:63: `5.rem_euclid(i32::from(e_l))`, whose divisor may be zero or negative",
    ),
    ("NoStep.cfg", "not translated: the missing definition Step"),
    (
        "NotANode.cfg",
        "not translated: InitNode, whose value is not a Node",
    ),
    (
        "Sequence.cfg",
        "Sequence.tla:6:63: not translated: the standard operator Len, which is not in TLA-core here",
    ),
    (
        "Unbounded.cfg",
        "Unbounded.tla:6:40: not translated: an unbounded quantifier",
    ),
    (
        "Powerset.cfg",
        "Powerset.tla:6:75: not translated: the operator Powerset",
    ),
    (
        "Tuple.cfg",
        "Tuple.tla:6:63: not translated: a sequence of more than one element",
    ),
];

#[test]
fn refuses_what_it_cannot_translate() {
    let dir = scratch("gen_refusals");
    for (config, message) in REFUSALS {
        let spec = fixture("nodes");
        let cfg = fixture(&format!("nodes/{config}"));
        let out = dir.join("out.rs");
        let output = run_gen(&[
            spec.to_str().unwrap(),
            cfg.to_str().unwrap(),
            out.to_str().unwrap(),
        ]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{config}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(message),
            "{config}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_node_without_local_events_converts_its_messages_into_events() {
    let dir = scratch("gen_plain");
    let out = dir.join("plain.rs");
    let spec = fixture("nodes");
    let config = fixture("nodes/Plain.cfg");
    let output = run_gen(&[
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        out.to_str().unwrap(),
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.contains("pub enum Event {"), "{text}");
    assert!(text.contains("impl From<Message> for Event {"), "{text}");
    assert!(!text.contains("LOCAL_EVENT"), "{text}");
}
