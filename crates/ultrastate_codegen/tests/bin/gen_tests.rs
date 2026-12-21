// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `gen` as a process: each run loads its own model.

use crate::utils_tests::{
    assert_code_contains, assert_code_lacks, fixture, generate_node, run_gen, rustc_lib, scratch,
    spec_scratch, stderr,
};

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
fn refuses_an_out_path_that_is_not_a_folder() {
    let dir = scratch("gen_out_not_a_folder");
    let out = dir.join("constructs.rs");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    for flags in [
        &["--folder_out_name=c"][..],
        &["--multiple_out_files", "--folder_out_name=c"],
    ] {
        let mut args = flags.to_vec();
        args.extend([
            spec.to_str().unwrap(),
            config.to_str().unwrap(),
            out.to_str().unwrap(),
        ]);
        let output = run_gen(&args);
        assert_eq!(output.status.code(), Some(1));
        assert!(
            stderr(&output).contains("is not a folder"),
            "{}",
            stderr(&output)
        );
        assert!(!out.exists());
    }
}

#[test]
fn a_check_crate_without_a_cluster_needs_one_initial_node() {
    let dir = scratch("gen_check_needs_cluster");
    let spec = fixture("");
    let config = fixture("Constructs.cfg");
    let output = run_gen(&[
        "--check_crate",
        "--folder_out_name=c",
        spec.to_str().unwrap(),
        config.to_str().unwrap(),
        dir.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains(
            "a check crate of Constructs.tla, whose InitNode takes a parameter: without a cluster \
             Constructs is a single state machine, whose InitNode takes none"
        ),
        "{}",
        stderr(&output)
    );
    assert!(!dir.join("c").exists() && !dir.join("c_check").exists());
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
    let (spec, dir) = spec_scratch("gen_crate", &fixture(""));
    let config = spec.join("Constructs.cfg");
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
const REFUSALS: [(&str, &str); 40] = [
    (
        "Overflow.cfg",
        "Overflow.tla:7:30: `i32::from(e_l) * i32::from(e_l)` may take values outside i32",
    ),
    (
        "ZeroDivisor.cfg",
        "ZeroDivisor.tla:6:63: `i32::rem_euclid(5, i32::from(e_l))`, whose divisor may be zero or negative",
    ),
    ("NoStep.cfg", "not translated: the missing definition Step"),
    (
        "NotANode.cfg",
        "not translated: InitNode, whose value is not a Node",
    ),
    (
        "Sequence.cfg",
        "Sequence.tla:6:63: not translated: Len of other than a sequence BSeq(S, n)",
    ),
    (
        "Unbounded.cfg",
        "Unbounded.tla:6:40: a quantifier without a set",
    ),
    (
        "Powerset.cfg",
        "Powerset.tla:6:75: not translated: the operator Powerset",
    ),
    (
        "Tuple.cfg",
        "Tuple.tla:6:63: not translated: a sequence of more than one element in Step, where no \
         BSeq(S, n) is expected",
    ),
    (
        "SeqUntyped.cfg",
        "SeqUntyped.tla:5:11: not translated: a sequence of more than one element in Two, where \
         no BSeq(S, n) is expected",
    ),
    // Neither branch alone fixes a type the other could take.
    (
        "SeqBranches.cfg",
        "SeqBranches.tla:6:25: not translated: a sequence of more than one element in Two, where \
         no BSeq(S, n) is expected",
    ),
    (
        "SeqArms.cfg",
        "SeqArms.tla:6:60: not translated: a sequence of more than one element in Two, where no \
         BSeq(S, n) is expected",
    ),
    // A value of a union where Message is expected: of a tag Message lacks, of a tag whose
    // fields differ, or of a union that holds none of Message's variants.
    (
        "ForwardTag.cfg",
        "ForwardTag.tla:12:61: not translated: the Event tagged \"Tick\" where a Message is \
         expected, which has no such variant",
    ),
    (
        "ForwardField.cfg",
        "ForwardField.tla:12:63: not translated: the Last tagged \"Set\" where a Message is \
         expected, whose variant of that tag has other fields",
    ),
    (
        "ForwardLocal.cfg",
        "ForwardLocal.tla:11:60: not translated: a LocalEvent where a Message is expected: \
         neither holds the other's variants",
    ),
    (
        "LetFunction.cfg",
        "LetFunction.tla:6:7: not translated: the LET function definition f",
    ),
    (
        "Recursive.cfg",
        "Recursive.tla:6:11: the definition Sum reaches itself",
    ),
    (
        "StateVariable.cfg",
        "StateVariable.tla:5:10: the state variable x in a node specification",
    ),
    (
        "NoSend.cfg",
        "NodeBase.tla:9:23: not translated: the field out of NodeOut, whose type no expression \
         fixes, as the outbox of a node that never sends",
    ),
    (
        "WideSet.cfg",
        "WideSet.tla:9:46: not translated: a set that may hold values in 0..=64, outside the \
         0..64 a bitset holds",
    ),
    (
        "NegativeElement.cfg",
        "NegativeElement.tla:9:15: not translated: a set that may hold values in -1..=-1, \
         outside the 0..64 a bitset holds",
    ),
    (
        "SetMapBool.cfg",
        "SetMapBool.tla:8:6: not translated: a set map of other than integers, where no set of \
         them is expected",
    ),
    (
        "DomainClash.cfg",
        "DomainClash.tla:6:1: not translated: the definition lowLevel and the definition \
         low_level, which both print as the constant LOW_LEVEL",
    ),
    (
        "OpenDomain.cfg",
        "OpenDomain.tla:7:20: not translated: a set that reads a parameter, a bound variable or \
         a LET definition, whose values the generator cannot list",
    ),
    (
        "LetBound.cfg",
        "LetBound.tla:7:20: not translated: a range a..b other than the set of a bound or of a \
         set filter",
    ),
    (
        "HelperClash.cfg",
        "HelperClash.tla:5:1: not translated: the operator Bit, whose function bit a helper of \
         the crate already takes",
    ),
    (
        "SeqPast.cfg",
        "SeqPast.tla:5:59: not translated: a sequence of 2 elements, past the capacity 1 of IntSeq1",
    ),
    (
        "SeqConcat.cfg",
        "SeqConcat.tla:5:59: not translated: q \\o r of sequences of other types",
    ),
    (
        "SeqApply.cfg",
        "SeqApply.tla:5:61: not translated: a sequence applied to more than one argument",
    ),
    (
        "SeqDomain.cfg",
        "SeqDomain.tla:5:59: not translated: a sequence [i \\in S |-> e] over other than 1..n",
    ),
    (
        "SeqFrom.cfg",
        "SeqFrom.tla:5:59: not translated: a sequence [i \\in S |-> e] over other than 1..n",
    ),
    (
        "SeqTwo.cfg",
        "SeqTwo.tla:5:59: not translated: a function of more than one argument",
    ),
    (
        "SeqLen.cfg",
        "SeqLen.tla:5:61: not translated: Len of other than a sequence BSeq(S, n)",
    ),
    (
        "SeqWide.cfg",
        "SeqWide.tla:6:14: not translated: a sequence of capacity 70000 holding 70000 scalar \
         values, past the 65535 a sequence struct holds",
    ),
    (
        "SeqRecords.cfg",
        "SeqRecords.tla:8:14: not translated: a sequence of capacity 11000 holding 66000 scalar \
         values, past the 65535 a sequence struct holds",
    ),
    // An item of a union holds its tag and its largest variant: 5 scalar values here.
    (
        "SeqUnion.cfg",
        "SeqUnion.tla:8:14: not translated: a sequence of capacity 13108 holding 65540 scalar \
         values, past the 65535 a sequence struct holds",
    ),
    (
        "SeqHuge.cfg",
        "SeqHuge.tla:6:14: not translated: a sequence of capacity 300 holding 90300 scalar \
         values, past the 65535 a sequence struct holds",
    ),
    (
        "SeqClash.cfg",
        "SeqClash.tla:6:28: not translated: the definition BoolSeq2 (SeqClash.tla:5) and the \
         sequences at SeqClash.tla:6, which both print as the type BoolSeq2",
    ),
    (
        "HyphenClash.cfg",
        "HyphenClash.tla:5:1: not translated: the strings \"view-change\" and \"view_change\" \
         of Mode, which both name the variant ViewChange",
    ),
    (
        "DigitTag.cfg",
        "DigitTag.tla:6:1: not translated: the string \"2pc\" of Message, which names no Rust \
         variant",
    ),
    (
        "SeqClashLater.cfg",
        "SeqClashLater.tla:5:1: not translated: the definition BoolSeq2 (SeqClashLater.tla:5) and \
         the sequences at SeqClashLater.tla:6, which both print as the type BoolSeq2",
    ),
];

#[test]
fn refuses_what_it_cannot_translate() {
    let dir = scratch("gen_refusals");
    for (config, message) in REFUSALS {
        let spec = fixture("nodes");
        let cfg = fixture(&format!("nodes/{config}"));
        let output = run_gen(&[
            "--folder_out_name=refused",
            spec.to_str().unwrap(),
            cfg.to_str().unwrap(),
            dir.to_str().unwrap(),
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
        assert!(!dir.join("refused").exists(), "{config}");
    }
}

#[test]
fn a_node_without_local_events_converts_its_messages_into_events() {
    let lib = generate_node("Plain.cfg", "plain", &[]);
    let text = std::fs::read_to_string(&lib).unwrap();
    assert_code_contains(&text, "pub struct Event(EventCase);");
    assert_code_contains(&text, "impl From<Message> for Event {");
    assert_code_lacks(&text, "LOCAL_EVENT");
}

/// Each fixture whose crate once failed to compile, and a line its crate must hold.
const COMPILES: [(&str, &str); 8] = [
    (
        "ArmEvent.cfg",
        "Event(EventCase::Set { l: e_l }) => step_set(s, e, e_l),",
    ),
    (
        "ForwardOpt.cfg",
        "fn step_set(s: Node, e_l: Int) -> NodeOut {\n    NodeOut {\n        node: s,\n        \
         out: Some(Message(MessageCase::Set { l: e_l })),",
    ),
    ("HoistTail.cfg", "let top_value = top(s);"),
    (
        "Literal.cfg",
        "i32::rem_euclid(7, 3) + i32::div_euclid(-7, 2)",
    ),
    (
        "TidyRem.cfg",
        "r.c = i32::from(s.a) < i32::from(s.b).rem_euclid(300);",
    ),
    (
        "Widen.cfg",
        "r.last = Event::from(Message(MessageCase::Set { l: e_l }));",
    ),
    // The string "view-change" and the tag "do-view-change" hold a hyphen.
    ("Hyphen.cfg", "            r.mode = Mode::ViewChange;"),
    (
        "Hyphen.cfg",
        "Event(EventCase::DoViewChange) => step_do_view_change(s),",
    ),
];

#[test]
fn each_crate_that_once_failed_to_compile_compiles() {
    for (config, line) in COMPILES {
        let name = config.trim_end_matches(".cfg").to_lowercase();
        let lib = generate_node(config, &name, &[]);
        let text = std::fs::read_to_string(&lib).unwrap();
        assert_code_contains(&text, line);
        let out = lib.parent().unwrap();
        let output = rustc_lib(&lib, out, &["-D", "warnings"]);
        assert!(
            output.status.success(),
            "{config}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
