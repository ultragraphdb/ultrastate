// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The classes of an arm whose calls the obligations abstract: each node, the outcomes of its
//! class, and what the arm keeps of the node.

use std::sync::atomic::{AtomicU64, Ordering};

use ultrastate_tla::{ObligationSettings, Obligations, Value};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::synod_model;
use crate::utils_tests::synod_values::{field, synod_oracle};

/// Settings that abstract every call.
fn abstracted() -> ObligationSettings {
    ObligationSettings::new().with_abstraction_limit(0)
}

/// The position of the arm `tag`.
fn position(obligations: &Obligations<'_>, tag: &str) -> usize {
    let mut arms = obligations.arms().iter();
    arms.position(|arm| arm.tag() == tag).unwrap()
}

#[test]
fn an_arm_checked_jointly_has_no_classes() {
    let obligations = Obligations::new(synod_model(), ObligationSettings::new()).unwrap();
    for index in 0..obligations.arms().len() {
        assert!(obligations.classes(index).unwrap().is_none());
    }
}

#[test]
fn the_outcomes_of_start_polling_are_steps_on_every_node_and_event() {
    let obligations = Obligations::new(synod_model(), abstracted()).unwrap();
    let polling = position(&obligations, "StartPolling");
    let classes = obligations.classes(polling).unwrap().unwrap();
    // 1,000 values of prevVotes, 3 of status, 16 events, and two of the fields not read.
    assert_eq!(classes.pairs(), 96_000);
    assert_eq!(classes.events().len(), 16);
    let names: Vec<String> = (obligations.field_pairs().unwrap().iter())
        .map(|(name, _, _)| (*name).to_owned())
        .collect();
    let compared = AtomicU64::new(0);
    let failure = classes
        .visit(|node, first| {
            for (at, event) in classes.events().iter().enumerate() {
                let outcome = &classes.outcomes()[first + at];
                let step = synod_oracle().step(node, event).unwrap();
                let same = |a: &Value, b: &Value| a.equals(b).unwrap();
                if !same(&field(&step, "out"), &field(outcome.result(), "out")) {
                    return Some(format!("out: {node} {event}"));
                }
                for (name, kept) in names.iter().zip(outcome.kept()) {
                    let next = field(outcome.result(), "node");
                    let expected = if *kept {
                        field(node, name)
                    } else {
                        field(&next, name)
                    };
                    if !same(&field(&field(&step, "node"), name), &expected) {
                        return Some(format!("{name}: {node} {event}"));
                    }
                }
                let _: u64 = compared.fetch_add(1, Ordering::Relaxed);
            }
            None
        })
        .unwrap();
    assert_eq!(failure, None);
    assert_eq!(compared.into_inner(), 96_000);
}

#[test]
pub fn the_failure_is_at_the_least_node_whatever_the_threads() {
    let found = [1, 8].map(|threads| {
        let settings = abstracted().with_threads(threads);
        let obligations = Obligations::new(synod_model(), settings).unwrap();
        let polling = position(&obligations, "StartPolling");
        let classes = obligations.classes(polling).unwrap().unwrap();
        let polls = |node: &Value| field(node, "status").to_string() == "\"polling\"";
        let failure = classes.visit(|node, _| polls(node).then(|| node.to_string()));
        failure.unwrap().unwrap()
    });
    assert_eq!(found[0], found[1]);
}

/// For each event of the arm `tag` on the node whose fields `values` names, whether the arm
/// keeps `names`, and what it writes to the others.
fn outcomes(obligations: &Obligations<'_>, tag: &str, at: &str) -> Vec<String> {
    let classes = obligations
        .classes(position(obligations, tag))
        .unwrap()
        .unwrap();
    let pairs = obligations.field_pairs().unwrap();
    let found = classes.visit(|node, first| {
        node.to_string().contains(at).then(|| {
            let outcomes = classes.outcomes()[first..]
                .iter()
                .take(classes.events().len());
            outcomes
                .map(|outcome| {
                    let next = field(outcome.result(), "node");
                    let written = (pairs.iter().zip(outcome.kept()))
                        .filter(|(_, kept)| !**kept)
                        .map(|((name, _, _), _)| format!("{name}={}", field(&next, name)));
                    written.collect::<Vec<_>>().join(" ")
                })
                .collect()
        })
    });
    found.unwrap().unwrap()
}

#[test]
fn an_outcome_marks_each_field_kept_and_holds_each_field_written() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_outcome_marks_each_field_kept_and_holds_each_field_written",
        || {
            let model = fixture_model("ObligationClasses");
            let obligations = Obligations::new(&model, abstracted()).unwrap();
            // `one` has one value, which counts as written; `flag` and the x that Shared reads
            // outside the call have the class's value.
            assert_eq!(
                outcomes(
                    &obligations,
                    "Free",
                    "x |-> 3, w |-> 0, one |-> 7, flag |-> TRUE"
                ),
                ["w=1 one=7 flag=TRUE", "w=2 one=7 flag=TRUE"]
            );
            assert_eq!(
                outcomes(
                    &obligations,
                    "Free",
                    "x |-> 3, w |-> 0, one |-> 7, flag |-> FALSE"
                ),
                ["one=7 flag=FALSE", "one=7 flag=FALSE"]
            );
            assert_eq!(
                outcomes(&obligations, "Shared", "x |-> 3"),
                ["x=3 w=3 one=7", "x=3 w=3 one=7"]
            );
            assert_eq!(
                outcomes(&obligations, "Leak", "x |-> 1"),
                ["x=2 one=7", "x=2 one=7"]
            );
        },
    );
}

#[test]
pub fn an_arm_that_keeps_a_part_of_a_field_has_no_classes() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_that_keeps_a_part_of_a_field_has_no_classes",
        || {
            let model = fixture_model("ObligationClasses");
            let obligations = Obligations::new(&model, abstracted()).unwrap();
            let part = position(&obligations, "Part");
            let error = obligations.classes(part).err().unwrap().to_string();
            assert!(error.contains("keeps a part of f alone"), "{error}");
            assert!(obligations.classes(99).is_err());
        },
    );
}

#[test]
fn the_other_nodes_differ_from_the_first_in_every_part_not_read() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_other_nodes_differ_from_the_first_in_every_part_not_read",
        || {
            let model = fixture_model("ObligationClasses");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let seen = std::sync::Mutex::new(Vec::new());
            let found = obligations.visit_pairs(|pair| {
                if pair.arm() == "Joint" && pair.kind() != ultrastate_tla::PairKind::Sampled {
                    seen.lock().unwrap().push(pair.node().to_string());
                }
                None::<()>
            });
            let visit = found.unwrap();
            let joint = &visit.arms()[position(&obligations, "Joint")];
            assert_eq!((joint.exact(), joint.refilled()), (2, 2));
            let mut seen = seen.into_inner().unwrap();
            seen.sort();
            seen.dedup();
            let first = "[x |-> 0, w |-> 0, one |-> 7, flag |-> FALSE, f |-> \
                         (0 :> [got |-> FALSE, v |-> 1] @@ 1 :> [got |-> FALSE, v |-> 1]), \
                         pair |-> <<0, \"a\">>, set |-> {}]";
            let other = "[x |-> 1, w |-> 1, one |-> 7, flag |-> TRUE, f |-> \
                         (0 :> [got |-> TRUE, v |-> 0] @@ 1 :> [got |-> TRUE, v |-> 0]), \
                         pair |-> <<1, \"b\">>, set |-> {0}]";
            assert_eq!(seen, [first, other]);
        },
    );
}
