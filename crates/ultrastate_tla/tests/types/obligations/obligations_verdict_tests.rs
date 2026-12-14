// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The verdict on one step result: its shape, the next node and the outbox.

use ultrastate_tla::{
    ObligationError, ObligationSettings, ObligationSubject, Obligations, Violation,
};

use super::obligations_check_tests::abstraction;
use crate::utils_tests::process::{failure, fixture_model, in_own_process};

#[test]
fn the_outbox_and_the_step_result_are_checked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_outbox_and_the_step_result_are_checked",
        || {
            abstraction(ObligationSettings::new(), |o| {
                let burst = failure(o.check_arm("Burst"));
                let expected = Violation::TooManyMessages {
                    sent: 2,
                    capacity: 1,
                };
                assert_eq!(burst.violation(), &expected);
                let stray = failure(o.check_arm("Stray"));
                let Violation::MessageOutside { position, message } = stray.violation() else {
                    panic!("{stray}")
                };
                assert_eq!(
                    (*position, message.as_str()),
                    (1, "[tag |-> \"Note\", v |-> 7]")
                );
                let bare = failure(o.check_arm("Bare"));
                assert!(matches!(bare.violation(), Violation::NotAStepResult(_)));
                // Booleans, tuples, subsets and functions in Node, updated through `@`.
                let note = o.check_arm("Note").unwrap();
                assert_eq!(note.joint(), 4 * 4 * 4);
                let reads = o
                    .arms()
                    .iter()
                    .find(|arm| arm.tag() == "Note")
                    .unwrap()
                    .reads();
                assert_eq!(reads, ["set", "f"]);
                o.check_reads("Note", &["set", "f"], 2_000, 3).unwrap();
            });
        },
    );
}

#[test]
fn a_node_outside_node_names_why() {
    let _peak_mb = in_own_process(module_path!(), "a_node_outside_node_names_why", || {
        abstraction(ObligationSettings::new(), |o| {
            let cases = [
                ("Shrink", "[x |-> 0] has other fields"),
                ("Scalar", "1 is not a record"),
                ("Widen", "its field f is (0 :> 0 @@ 1 :> 0 @@ 2 :> 0)"),
                ("Pair", "its field pair is <<0>>"),
                ("Flag", "its field flag is 1"),
                ("Set", "its field set is {5}"),
                ("Word", "its field pair is <<0, \"c\">>"),
            ];
            for (tag, why) in cases {
                let outside = failure(o.check_arm(tag));
                assert_eq!(
                    outside.violation(),
                    &Violation::NodeOutside(why.to_owned()),
                    "{tag}"
                );
            }
        });
    });
}

#[test]
fn a_step_result_with_more_fields_than_node_and_out_is_refused() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_step_result_with_more_fields_than_node_and_out_is_refused",
        || {
            let model = fixture_model("Admission");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let extra = failure(obligations.check_arm("Extra"));
            let Violation::NotAStepResult(value) = extra.violation() else {
                panic!("{extra}")
            };
            assert!(value.contains("junk |-> 1"), "{value}");
        },
    );
}

#[test]
fn a_declared_outbox_and_a_sequence_field_are_checked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_declared_outbox_and_a_sequence_field_are_checked",
        || {
            let model = fixture_model("Outbox");
            let o = Obligations::new(&model, ObligationSettings::new()).unwrap();
            // NodeOut == [node : Node, out : BSeq(Message, 3)].
            assert_eq!(o.capacity(), 3);
            let reads = |tag: &str| {
                let arm = o.arms().iter().find(|arm| arm.tag() == tag).unwrap();
                arm.reads().to_vec()
            };
            // q has 1 + 2 + 4 values; Push and Pop read it alone, through Len, Append, Head
            // and Tail.
            for tag in ["Push", "Pop"] {
                assert_eq!(o.check_arm(tag).unwrap().joint(), 7 * 2, "{tag}");
                assert_eq!(reads(tag), ["q"], "{tag}");
                o.check_reads(tag, &["q"], 2_000, 7).unwrap();
            }
            // Three and two messages: within the outbox's three.
            assert_eq!(o.check_arm("Broadcast").unwrap().joint(), 2);
            assert_eq!(o.check_arm("Echo").unwrap().joint(), 3 * 2);
            assert_eq!(reads("Echo"), ["n"]);
            // A read left out is detected.
            assert!(matches!(
                o.check_reads("Pop", &[], 2_000, 7),
                Err(ObligationError::ReadsIncomplete { .. })
            ));
            // The first queue of two, the shortest first: <<0, 0>>.
            let grow = failure(o.check_arm("Grow"));
            assert_eq!(grow.subject(), &ObligationSubject::Arm("Grow".to_owned()));
            assert_eq!(grow.state(), "[q |-> <<0, 0>>, n |-> 0]");
            assert_eq!(grow.event(), Some("[tag |-> \"Grow\", v |-> 0]"));
            let longer = Violation::NodeOutside("its field q is <<0, 0, 0>>".to_owned());
            assert_eq!(grow.violation(), &longer);
            let stray = failure(o.check_arm("Stray"));
            let outside = Violation::NodeOutside("its field q is <<2>>".to_owned());
            assert_eq!(stray.violation(), &outside);
            let flood = failure(o.check_arm("Flood"));
            let four = Violation::TooManyMessages {
                sent: 4,
                capacity: 3,
            };
            assert_eq!(flood.violation(), &four);
        },
    );
}

#[test]
fn the_outbox_is_checked_against_node_out_as_the_specification_writes_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_outbox_is_checked_against_node_out_as_the_specification_writes_it",
        || {
            // The configuration replaces NodeOut by an outbox of four messages; Outbox's
            // NodeOut holds three.
            let model = fixture_model("OutboxReplaced");
            assert!(model.overrides("NodeOut"));
            let o = Obligations::new(&model, ObligationSettings::new()).unwrap();
            assert_eq!(o.capacity(), 3);
            assert_eq!(o.check_arm("Broadcast").unwrap().joint(), 2);
            let flood = failure(o.check_arm("Flood"));
            let four = Violation::TooManyMessages {
                sent: 4,
                capacity: 3,
            };
            assert_eq!(flood.violation(), &four);
        },
    );
}
