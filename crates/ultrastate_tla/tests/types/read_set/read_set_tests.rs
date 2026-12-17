// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Read sets that leave out a field the arm depends on make a failing arm hold: each case
//! fails only if the field is read.

use ultrastate_tla::{ObligationSettings, ObligationSubject, Obligations, Violation};

use crate::utils_tests::process::{failure, fixture_model, in_own_process, synod};
use crate::utils_tests::reads;

const FORGET_ONE_VOTE: (&str, &str) = (
    "[] e.tag = \"Forget\" -> Quiet(Blank(s))",
    "[] e.tag = \"Forget\" -> Quiet([s EXCEPT !.prevVotes[s.me].got = FALSE])",
);

#[test]
pub fn a_field_updated_in_part_below_a_sentinel_record_is_read() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_field_updated_in_part_below_a_sentinel_record_is_read",
        || {
            // The vote slot keeps its ballot: a slot with a ballot and got = FALSE is neither
            // NoVote nor a vote.
            let model = synod("forget_one_vote", &[FORGET_ONE_VOTE], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            assert_eq!(reads(&obligations, "Forget"), ["me", "prevVotes"]);
            let forget = failure(obligations.check());
            assert_eq!(
                forget.subject(),
                &ObligationSubject::Arm("Forget".to_owned())
            );
            let Violation::NodeOutside(why) = forget.violation() else {
                panic!("{forget}")
            };
            assert!(why.starts_with("its field prevVotes is "), "{why}");
        },
    );
}

#[test]
pub fn an_operator_the_configuration_replaces_is_read_through_its_replacement() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_the_configuration_replaces_is_read_through_its_replacement",
        || {
            let model = fixture_model("Override");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            assert_eq!(reads(&obligations, "Go"), ["z"]);
            let go = failure(obligations.check());
            assert_eq!(go.state(), "[x |-> 0, y |-> 0, z |-> 1]");
            let expected = Violation::NodeOutside("its field y is 5".to_owned());
            assert_eq!(go.violation(), &expected);
        },
    );
}

#[test]
fn s_placed_in_a_record_and_read_through_it_is_read_whole() {
    let _peak_mb = in_own_process(
        module_path!(),
        "s_placed_in_a_record_and_read_through_it_is_read_whole",
        || {
            let model = fixture_model("Boxed");
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            assert_eq!(reads(&obligations, "Go"), ["x", "y"]);
            let go = failure(obligations.check());
            assert_eq!(go.state(), "[x |-> 1, y |-> 0]");
        },
    );
}
