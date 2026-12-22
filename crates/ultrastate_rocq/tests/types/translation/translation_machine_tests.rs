// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::Translation;

use crate::utils_tests::{copied_timers, replace_in, scratch, timers_rocq};

/// The refusal of the table of timers with `old` replaced by `new` in the file `path`.
fn refused(name: &str, path: &str, old: &str, new: &str) -> String {
    let rocq = copied_timers(&scratch(name));
    replace_in(&rocq.join(path), old, new);
    Translation::read(&rocq).unwrap_err().to_string()
}

#[test]
fn test_the_committed_files_are_those_of_the_specification() {
    let rocq = timers_rocq();
    for file in Translation::read(&rocq).unwrap().files().unwrap() {
        let path = rocq.join("out").join(file.path());
        let committed = std::fs::read_to_string(&path).unwrap();
        assert_eq!(committed, file.text(), "{}", path.display());
    }
}

#[test]
fn test_a_message_that_is_no_union_of_records_is_refused() {
    let refusal = refused(
        "machine_message",
        "../spec/Timers.tla",
        "Message == [tag : {\"Expired\"}, slot : Slot]",
        "Message == Slot",
    );
    assert!(refusal.contains("no union of record sets"), "{refusal}");
}

#[test]
fn test_a_step_of_another_result_is_refused() {
    let refusal = refused(
        "machine_step",
        "../spec/Timers.tla",
        "Quiet(s) == [node |-> s, out |-> <<>>]",
        "Quiet(s) == s",
    );
    assert!(refusal.contains("Timers"), "{refusal}");
}

#[test]
fn test_a_variable_outside_node_is_refused() {
    let refusal = refused(
        "machine_type",
        "TimersInvariant.tla",
        "TypeOK == table \\in Node",
        "TypeOK == table \\in Slot",
    );
    assert!(refusal.contains("TimersInvariant"), "{refusal}");
}

#[test]
fn test_a_next_that_is_no_step_by_an_event_is_refused() {
    let refusal = refused(
        "machine_next",
        "TimersInvariant.tla",
        "table' = Step(table, e).node",
        "table' = table",
    );
    assert!(refusal.contains("not a single machine"), "{refusal}");
}

#[test]
fn test_events_that_are_the_set_of_messages_are_refused() {
    let refusal = refused(
        "machine_events",
        "../spec/Timers.tla",
        "    \\cup [tag : {\"Expire\"}, now : Time]\n",
        "    \\cup [tag : {\"Expire\"}, now : Time]\n    \\cup Message\n",
    );
    assert!(refusal.contains("no union of record sets"), "{refusal}");
}
