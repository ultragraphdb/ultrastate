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

/// The run writes the folders' file beside a specification that has none, in time for a model in
/// a folder of its own to resolve the specification through it; a later run follows the file as
/// edited and leaves it as it is.
#[test]
fn writes_the_default_paths_once_and_follows_them() {
    let (spec, dir) = spec_scratch("gen_default_paths", &fixture("nodes"));
    let models = spec.join("models");
    std::fs::create_dir_all(&models).unwrap();
    let _bytes = std::fs::copy(spec.join("Plain.cfg"), models.join("MCPlain.cfg")).unwrap();
    let root = "---- MODULE MCPlain ----\nEXTENDS Plain\n====\n";
    std::fs::write(models.join("MCPlain.tla"), root).unwrap();
    let file = spec.parent().unwrap().join("config.path");
    let run = |from: &std::path::Path| {
        let cfg = models.join("MCPlain.cfg");
        let paths = [from, &*cfg, &*dir].map(|path| path.to_str().unwrap().to_owned());
        let output = run_gen(&["--folder_out_name=plain", &paths[0], &paths[1], &paths[2]]);
        assert!(output.status.success(), "{}", stderr(&output));
        stderr(&output)
    };
    assert!(run(&spec).contains("config.path"));
    let written = std::fs::read_to_string(&file).unwrap();
    assert!(
        written.ends_with(
            "\nspec = spec\nconfig = spec/models\nlib = spec/lib\npaper = paper\nout = out\n"
        ),
        "{written}"
    );
    let moved = spec.parent().unwrap().join("moved");
    std::fs::create_dir_all(&moved).unwrap();
    for entry in std::fs::read_dir(&spec).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            std::fs::rename(&path, moved.join(path.file_name().unwrap())).unwrap();
        }
    }
    let edited = written.replace("\nspec = spec\n", "\nspec = moved\n");
    std::fs::write(&file, &edited).unwrap();
    assert!(!run(&moved).contains("config.path"));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), edited);
}

/// The folder that holds the specification may also be the models' or the out folder: the file
/// names it `.`, and the next run reads it.
#[test]
fn names_the_folder_of_the_paths_file_by_a_dot() {
    let (spec, dir) = spec_scratch("gen_dot_paths", &fixture("nodes"));
    let folder = dir.parent().unwrap();
    let cfg = folder.join("MCPlain.cfg");
    let _bytes = std::fs::copy(spec.join("Plain.cfg"), &cfg).unwrap();
    let root = "---- MODULE MCPlain ----\nEXTENDS Plain\n====\n";
    std::fs::write(folder.join("MCPlain.tla"), root).unwrap();
    let paths = [&*spec, &*cfg, folder].map(|path| path.to_str().unwrap());
    for _ in 0..2 {
        let output = run_gen(&[&["--folder_out_name=plain"][..], &paths[..]].concat());
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let written = std::fs::read_to_string(folder.join("config.path")).unwrap();
    assert!(
        written.ends_with("\nspec = spec\nconfig = .\nlib = spec/lib\npaper = paper\nout = .\n"),
        "{written}"
    );
}

/// No file is written for an out folder elsewhere, whose crates would not find it.
#[test]
fn writes_no_paths_for_an_out_folder_elsewhere() {
    let (spec, _) = spec_scratch("gen_paths_elsewhere", &fixture("nodes"));
    let (_, out) = spec_scratch("gen_paths_elsewhere_out", &fixture("nodes"));
    let cfg = spec.join("Plain.cfg");
    let paths = [&*spec, &*cfg, &*out].map(|path| path.to_str().unwrap());
    let output = run_gen(&[&["--folder_out_name=plain"][..], &paths[..]].concat());
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!stderr(&output).contains("config.path"));
    assert!(!spec.parent().unwrap().join("config.path").exists());
    assert!(!out.parent().unwrap().join("config.path").exists());
}
