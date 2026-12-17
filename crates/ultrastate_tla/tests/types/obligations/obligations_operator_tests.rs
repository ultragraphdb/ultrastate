// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The check of an abstracted operator on its own: which calls are abstracted, and how an
//! operator's own failure is confirmed before it is reported.

use ultrastate_tla::{
    ObligationError, ObligationFailure, ObligationSettings, ObligationSubject, Obligations,
    Violation,
};

use crate::utils_tests::process::{failure, fixture_model, in_own_process, synod};
use crate::utils_tests::reads;

const NO_BALLOT_CASE: (&str, &str) = ("IF mb = NoBallot THEN NoDecree\n      ELSE ", "");

/// The obligations of the fixture `FrameReads`, every arm abstracted, with `budget`.
fn frame_reads(budget: u64, body: impl FnOnce(&Obligations<'_>)) {
    let model = fixture_model("FrameReads");
    let settings = ObligationSettings::new()
        .with_abstraction_limit(0)
        .with_budget(budget);
    body(&Obligations::new(&model, settings).unwrap());
}

/// The operator failure of `Get` called by the arm `arm`.
fn get_failed(failure: &ObligationFailure, arm: &str) {
    let subject = ObligationSubject::Operator {
        operator: "Get".to_owned(),
        arm: arm.to_owned(),
    };
    assert_eq!(failure.subject(), &subject);
    assert_eq!(failure.event(), None);
    assert!(failure.state().starts_with("[x |-> -1,"), "{failure}");
    assert_eq!(failure.location().line(), 12);
    assert!(matches!(failure.violation(), Violation::Evaluation(_)));
}

#[test]
pub fn an_operator_that_reads_more_of_steps_frame_than_s_is_not_abstracted() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_that_reads_more_of_steps_frame_than_s_is_not_abstracted",
        || {
            frame_reads(200_000_000, |o| {
                // Off reads e, Plus the bound i: neither is abstracted, and the joint check
                // finds what they hide.
                for tag in ["UsesE", "UsesBound"] {
                    let arm = o.arms().iter().find(|arm| arm.tag() == tag).unwrap();
                    assert!(arm.operators().is_empty(), "{tag}");
                    assert_eq!(reads(o, tag), ["x"]);
                    let found = failure(o.check_arm(tag));
                    assert_eq!(found.subject(), &ObligationSubject::Arm(tag.to_owned()));
                    let expected = Violation::NodeOutside("its field x is 9".to_owned());
                    assert_eq!(found.violation(), &expected, "{tag}");
                }
            });
        },
    );
}

#[test]
fn an_operator_failure_the_joint_check_refutes_is_spurious() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_failure_the_joint_check_refutes_is_spurious",
        || {
            frame_reads(200_000_000, |o| {
                let report = o.check_arm("Guarded").unwrap();
                assert!(!report.is_abstracted());
                assert_eq!(report.evaluations(), 5 * 256 * 4);
                get_failed(report.spurious().unwrap(), "Guarded");
            });
        },
    );
}

#[test]
pub fn an_operator_failure_past_the_budget_is_confirmed_on_its_node_or_left_unconfirmed() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_operator_failure_past_the_budget_is_confirmed_on_its_node_or_left_unconfirmed",
        || {
            // Get's own check runs 5 * 256 evaluations; the arms' joint checks 4 times more.
            frame_reads(2_000, |o| {
                let Err(ObligationError::OverBudget {
                    abstracted: None,
                    unconfirmed: Some(unconfirmed),
                    ..
                }) = o.check_arm("Guarded")
                else {
                    panic!("Guarded was decided")
                };
                get_failed(&unconfirmed, "Guarded");
                let confirmed = failure(o.check_arm("Unguarded"));
                let arm = ObligationSubject::Arm("Unguarded".to_owned());
                assert_eq!(confirmed.subject(), &arm);
                assert!(confirmed.state().starts_with("[x |-> -1,"), "{confirmed}");
                assert!(matches!(confirmed.violation(), Violation::Evaluation(_)));
            });
        },
    );
}

#[test]
pub fn max_vote_dec_without_its_no_ballot_case_fails_in_start_polling() {
    let _peak_mb = in_own_process(
        module_path!(),
        "max_vote_dec_without_its_no_ballot_case_fails_in_start_polling",
        || {
            let model = synod("no_ballot_case", &[NO_BALLOT_CASE], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let joint = failure(obligations.check());
            assert_eq!(
                joint.subject(),
                &ObligationSubject::Arm("StartPolling".to_owned())
            );
            assert!(joint.event().unwrap().contains("\"StartPolling\""));
            assert!(joint.state().contains("prevVotes |->"));
            assert!(matches!(joint.violation(), Violation::Evaluation(_)));
            // Abstracted, MaxVoteDec fails on its own, over prevVotes alone; the joint check
            // confirms it as the arm's failure.
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            let abstracted = Obligations::new(&model, settings).unwrap();
            assert_eq!(failure(abstracted.check_arm("StartPolling")), joint);
            // Past the budget of the joint check, the arm on MaxVoteDec's failing node, which
            // is not trying, does not call it: the failure stays unconfirmed.
            let narrow = Obligations::new(&model, settings.with_budget(10_000)).unwrap();
            let Err(ObligationError::OverBudget {
                unconfirmed: Some(operator),
                ..
            }) = narrow.check_arm("StartPolling")
            else {
                panic!("StartPolling was decided")
            };
            assert_eq!(
                operator.subject(),
                &ObligationSubject::Operator {
                    operator: "MaxVoteDec".to_owned(),
                    arm: "StartPolling".to_owned(),
                }
            );
            assert_eq!(operator.event(), None);
        },
    );
}
