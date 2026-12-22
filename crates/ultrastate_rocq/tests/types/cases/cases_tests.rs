// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

use ultrastate_rocq::{CaseLimits, Cases, Translation};

use crate::utils_tests::{Case, raft_cases, raft_rocq, rocq_gen, scratch, small_limits};

fn file<'c>(cases: &'c Cases, name: &str) -> &'c str {
    let found = cases.files().find(|(known, _)| *known == name);
    found.expect(name).1
}

#[test]
fn each_configuration_has_a_start_and_files_of_steps_and_states() {
    let names: Vec<&str> = raft_cases().files().map(|(name, _)| name).collect();
    assert_eq!(
        names,
        [
            "Two_start.v",
            "Two_steps_1.v",
            "Two_states_1.v",
            "ThreeBuggy_start.v",
            "ThreeBuggy_steps_1.v",
            "ThreeBuggy_states_1.v"
        ]
    );
}

#[test]
fn a_file_defines_its_helpers_before_the_translation_and_its_constants_after() {
    let text = file(raft_cases(), "Two_start.v");
    let helper = text.find("Definition at' ").unwrap();
    let import = text.find("From Proof Require Import Spec Exec.").unwrap();
    let instance = text
        .find("#[local] Instance constants' : Constants := mkConstants 2 1 false.")
        .unwrap();
    assert!(helper < import && import < instance);
    assert!(text.contains("Theorem agree : all_cases = true."));
    let buggy = file(raft_cases(), "ThreeBuggy_start.v");
    assert!(buggy.contains(":= mkConstants 3 2 true."));
}

#[test]
fn the_start_compares_init_node_equality_init_and_the_assumptions() {
    let text = file(raft_cases(), "Two_start.v");
    assert!(text.contains("Definition n0' : Node := (mkNode 0 0 false (-1) false)."));
    assert!(text.contains("init_nodes1' : list (Z * Node) := [\n  (0, n0');\n  (1, n1')]."));
    assert!(text.contains("(n0', n0', true)"));
    assert!(text.contains(
        "initial1' : list (list StateX) := [\n  [mkStateX (at' [(0, n0')] n1') [] [] []]]."
    ));
    assert!(text.contains("assumed1' : list (bool) := [\n  true]."));
    let buggy = file(raft_cases(), "ThreeBuggy_start.v");
    assert!(buggy.contains("assumed1' : list (bool) := [\n  false]."));
}

#[test]
fn a_node_is_defined_once_in_a_file_and_named_after() {
    let text = file(raft_cases(), "Two_steps_1.v");
    let definitions = text.matches("Definition n0' : Node").count();
    assert_eq!(definitions, 1);
    assert!(text.contains("(n0', (Raft 0 false), n0', [])"));
    assert!(text.contains("(Holds "));
}

#[test]
fn a_successor_is_written_as_what_changed() {
    let text = file(raft_cases(), "Two_states_1.v");
    assert!(text.contains("fun s' : StateX => ["));
    assert!(text.contains("mkStateX (put' (nodesX s') "));
    assert!(text.contains("(netX s') (begunX s') (heldX s')"));
}

#[test]
fn the_same_seed_gives_the_same_cases() {
    let rocq = raft_rocq();
    let translation = Translation::read(&rocq).unwrap();
    let again = Cases::compute(&rocq, &translation, &small_limits()).unwrap();
    let texts = |cases: &Cases| -> Vec<(String, String)> {
        let files = cases
            .files()
            .map(|(name, text)| (name.to_owned(), text.to_owned()));
        files.collect()
    };
    assert_eq!(texts(&again), texts(raft_cases()));
    assert_eq!(again.counts(), raft_cases().counts());
}

#[test]
fn cases_that_show_nothing_are_refused() {
    let rocq = raft_rocq();
    let translation = Translation::read(&rocq).unwrap();
    let Err(error) = Cases::compute(&rocq, &translation, &CaseLimits::new(0, 0, 1)) else {
        panic!("cases of no pair and no state");
    };
    let text = error.to_string();
    for missing in [
        "the arm \"Raft\" of Step is never taken",
        "the arm \"Holds\" of Step is never left untaken",
        "the action of events \"TimeoutNow\" in Next is never taken",
        "the property EndsWithItsTerm is never true",
        "the property StandsWhenReady is never false",
    ] {
        assert!(text.contains(missing), "{missing}: {text}");
    }
    assert!(!text.contains("constant"), "{text}");
    assert!(!text.contains("assumptions"), "{text}");
}

#[test]
fn the_raft_cases_show_each_conjunct_false_by_itself() {
    assert_eq!(raft_cases().notes(), &[] as &[String]);
}

/// The errors of the cases of a cell with the property `Long`, computed in a process of its own. In a state of term 0 the sequence is
/// empty, and `Ones[1]` has no value.
fn cases_of_long(name: &str, long: &str) -> String {
    let rocq = Case::cell(name)
        .with("EXTENDS Integers,", "EXTENDS Integers, Sequences,")
        .adding(&format!(
            "Event == LocalEvent \\cup Message\nOnes == [i \\in 1..nodes[0].term |-> 1]\nLong == {long}"
        ))
        .property("Long")
        .config("CONSTANTS N = 1 Max = 1 Buggy = FALSE\n")
        .folder();
    let output = rocq_gen(&[Path::new("--cases"), &scratch(name), &rocq]);
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_conjunct_without_a_value_in_a_false_property_counts_as_false() {
    let text = cases_of_long("cases_guarded", r"Len(Ones) >= 1 /\ Ones[1] = 1");
    assert!(!text.contains("does not evaluate"), "{text}");
    assert!(text.contains("the constant Max has one value"), "{text}");
}

#[test]
fn a_property_without_a_value_is_an_error() {
    let text = cases_of_long("cases_unguarded", r"Ones[1] = 1 /\ Len(Ones) >= 1");
    assert!(text.contains("Long does not evaluate"), "{text}");
}

#[test]
fn writing_replaces_the_files_written_before_and_keeps_the_others() {
    let dir = scratch("write");
    std::fs::write(dir.join("cases.txt"), "Old.v\n../Outside.v\nnotes.txt\n").unwrap();
    for name in ["Old.v", "Mine.v", "notes.txt"] {
        std::fs::write(dir.join(name), "").unwrap();
    }
    raft_cases().write(&dir).unwrap();
    assert!(!dir.join("Old.v").exists());
    assert!(dir.join("Mine.v").exists() && dir.join("notes.txt").exists());
    let index = std::fs::read_to_string(dir.join("cases.txt")).unwrap();
    assert_eq!(index.lines().count(), 6);
    for line in index.lines() {
        let text = std::fs::read_to_string(dir.join(line)).unwrap();
        assert_eq!(text, file(raft_cases(), line));
    }
}

#[test]
fn writing_into_a_file_is_an_error() {
    let dir = scratch("write_error");
    let blocked = dir.join("file");
    std::fs::write(&blocked, "").unwrap();
    let Err(error) = raft_cases().write(&blocked.join("cases")) else {
        panic!("a folder inside a file");
    };
    assert!(error.to_string().contains("file/cases"), "{error}");
}
