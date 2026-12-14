// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen` runs the obligations before it writes a crate, as a process: each run loads its own
//! model.

use crate::utils_tests::{fixture, generate_node, run_gen, scratch, stderr};

/// The obligations run before anything is written; with `--skip_obligations` the crate is
/// written and its header says they were not checked.
#[test]
fn refuses_a_model_whose_obligations_fail_unless_told_to_skip_them() {
    let dir = scratch("gen_unchecked");
    let spec = fixture("nodes");
    let cfg = fixture("nodes/Unchecked.cfg");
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
    assert!(lib.contains("\n// Obligations: not checked\n// Command:    gen --skip_obligations "));
}

#[test]
fn records_that_the_obligations_were_checked() {
    let lib = std::fs::read_to_string(generate_node("Plain.cfg", "plain_checked", &[])).unwrap();
    assert!(lib.contains("\n// Obligations: checked\n// Command:    gen --folder_out_name="));
}
