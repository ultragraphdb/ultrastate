// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The verdict on one step result: its shape, the next node and the outbox.

use ultrastate_tla::{ObligationSettings, Obligations, Violation};

use super::obligations_check_tests::abstraction;
use crate::utils_tests::process::{failure, fixture_model, in_own_process};

#[test]
fn the_outbox_and_the_step_result_are_checked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_outbox_and_the_step_result_are_checked",
        || {
            abstraction(ObligationSettings::new(1), |o| {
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
            abstraction(ObligationSettings::new(2), |o| {
                assert!(o.check_arm("Burst").is_ok());
            });
        },
    );
}

#[test]
fn a_node_outside_node_names_why() {
    let _peak_mb = in_own_process(module_path!(), "a_node_outside_node_names_why", || {
        abstraction(ObligationSettings::new(1), |o| {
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
            let obligations = Obligations::new(&model, ObligationSettings::new(1)).unwrap();
            let extra = failure(obligations.check_arm("Extra"));
            let Violation::NotAStepResult(value) = extra.violation() else {
                panic!("{extra}")
            };
            assert!(value.contains("junk |-> 1"), "{value}");
        },
    );
}
