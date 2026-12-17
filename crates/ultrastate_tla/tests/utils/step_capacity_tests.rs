// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a configuration replaces, whether the specification's text still gives the outbox's
//! capacity, and the refusal of a replaced `BSeq`.

use std::path::Path;

use ultrastate_tla::{NodeTypes, Refusal, Replacement, TlaModel};

use crate::utils_tests::process::{in_own_process, write_whole};

/// A node specification whose outbox's capacity, `Cap + Spare`, stands behind `StepOut` and
/// `Outs`, and the definitions the configurations put in their place.
const SPEC: &str = "---- MODULE Case ----
EXTENDS Integers, Sequences, BoundedSeq
CONSTANT More
Val == 0..1
Size(k) == k
Cap == 1
Spare == More
Node == [q : BSeq(Val, 2)]
Message == [tag : {\"M\"}, v : Val]
Event == Message
Outs == BSeq(Message, Cap + Spare)
StepOut == [node : Node, out : Outs]
NodeOut == StepOut
InitNode(p) == [q |-> <<>>]
Step(s, e) == CASE e.tag = \"M\" -> [node |-> s, out |-> <<>>]
MCOut == [node : Node, out : BSeq(Message, 4)]
MCOuts == BSeq(Message, 5)
MCCap == 6
MCBSeq(S, n) == UNION {[1..k -> S] : k \\in 0..(n + 1)}
====
";

/// The model of `SPEC` under the configuration lines `config`.
fn model(name: &str, config: &str) -> TlaModel {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("step_capacity")
        .join(name);
    let canonical = Path::new(env!("CARGO_MANIFEST_DIR")).join("tla/BoundedSeq.tla");
    std::fs::create_dir_all(folder.join("lib")).unwrap();
    let library = std::fs::read(canonical).unwrap();
    write_whole(&folder.join("lib/BoundedSeq.tla"), library);
    write_whole(&folder.join("Case.tla"), SPEC);
    let file = folder.join("Case.cfg");
    write_whole(&file, format!("CONSTANT More = 2\n{config}"));
    TlaModel::load(&file).unwrap()
}

/// Checks, in a process of its own, the replacements, the capacity and whether the text gives
/// it, under `config`.
fn check(name: &str, config: &str, lines: &[(&str, &str)], capacity: usize, written: bool) {
    let _peak_mb = in_own_process(module_path!(), name, || {
        let model = model(name, config);
        let found = model.replacements(&[]);
        let found: Vec<(&str, &str)> = (found.iter())
            .map(|replaced| (replaced.name(), replaced.line()))
            .collect();
        assert_eq!(found, lines);
        assert!(model.replacements(&[]).iter().all(Replacement::in_core));
        let types = NodeTypes::read(&model).unwrap();
        assert_eq!(types.capacity(), capacity);
        assert_eq!(types.capacity_is_written(), written);
    });
}

#[test]
fn a_model_that_replaces_nothing_reads_the_text() {
    let name = "a_model_that_replaces_nothing_reads_the_text";
    check(name, "", &[], 3, true);
}

#[test]
fn a_replaced_node_out_or_one_the_capacity_does_not_read_leaves_the_text() {
    let name = "a_replaced_node_out_or_one_the_capacity_does_not_read_leaves_the_text";
    let config = "CONSTANT Val = {0} Size(0) = 1 NodeOut <- MCOut\n";
    let lines = [
        ("Val", "Val = {0}"),
        ("Size", "Size = { <0, 1>}"),
        ("NodeOut", "NodeOut <- MCOut"),
    ];
    check(name, config, &lines, 3, true);
}

#[test]
fn a_replaced_result_gives_the_capacity() {
    let name = "a_replaced_result_gives_the_capacity";
    let lines = [("StepOut", "StepOut <- MCOut")];
    check(name, "CONSTANT StepOut <- MCOut\n", &lines, 4, false);
}

#[test]
fn a_replaced_outbox_gives_the_capacity() {
    let name = "a_replaced_outbox_gives_the_capacity";
    let lines = [("Outs", "Outs <- MCOuts")];
    check(name, "CONSTANT Outs <- MCOuts\n", &lines, 5, false);
}

#[test]
fn a_replaced_number_gives_the_capacity() {
    let name = "a_replaced_number_gives_the_capacity";
    let lines = [("Cap", "Cap <- MCCap")];
    check(name, "CONSTANT Cap <- MCCap\n", &lines, 8, false);
}

#[test]
pub fn a_replaced_bseq_is_refused_where_a_type_applies_it() {
    let name = "a_replaced_bseq_is_refused_where_a_type_applies_it";
    let _peak_mb = in_own_process(module_path!(), name, || {
        let model = model(name, "CONSTANT BSeq <- MCBSeq\n");
        let error = NodeTypes::read(&model).unwrap_err();
        let line = "BSeq <- MCBSeq".to_owned();
        assert_eq!(error.refusal(), &Refusal::ReplacedBSeq(line));
        let at = error
            .location()
            .map(|at| (at.module(), at.line(), at.column()));
        assert_eq!(at, Some(("Case", 8, 14)));
    });
}
