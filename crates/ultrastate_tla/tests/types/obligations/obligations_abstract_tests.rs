// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The abstracted check of an arm and the joint confirmation of its failures.

use ultrastate_tla::{
    ObligationError, ObligationSettings, ObligationSubject, Obligations, Violation,
};

use super::obligations_check_tests::abstraction;
use crate::utils_tests::process::{failure, in_own_process, synod};

const DECREE_PLUS_ONE: (&str, &str) = ("ELSE MaxVoteDec(s)])", "ELSE MaxVoteDec(s) + 1])");

#[test]
fn a_spurious_failure_of_the_abstraction_is_refuted_jointly() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_spurious_failure_of_the_abstraction_is_refuted_jointly",
        || {
            abstraction(ObligationSettings::new().with_abstraction_limit(0), |o| {
                let report = o.check_arm("Same").unwrap();
                let results: Vec<(&str, usize)> = report
                    .operators()
                    .iter()
                    .map(|operator| (operator.operator(), operator.results()))
                    .collect();
                assert_eq!(results, [("Low", 4), ("High", 4)]);
                // Low(s) # High(s) holds of no node: the abstracted check fails, the joint
                // check does not, and the failure is reported as spurious only.
                let spurious = report.spurious().unwrap();
                assert!(spurious.state().contains("abstracted as Low(s) = "));
                assert!(matches!(spurious.violation(), Violation::NodeOutside(_)));
                // 4 + 4 evaluations of the operators, 16 abstracted, 4 joint.
                assert_eq!((report.joint(), report.evaluations()), (4, 28));
            });
            abstraction(ObligationSettings::new(), |o| {
                let report = o.check_arm("Same").unwrap();
                assert!(!report.is_abstracted() && report.spurious().is_none());
            });
        },
    );
}

#[test]
pub fn an_abstracted_failure_is_reported_only_once_the_joint_check_reproduces_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_abstracted_failure_is_reported_only_once_the_joint_check_reproduces_it",
        || {
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            abstraction(settings.with_budget(20), |o| {
                let Err(ObligationError::OverBudget {
                    arm,
                    joint,
                    abstracted,
                    budget,
                    unconfirmed,
                }) = o.check_arm("Apart")
                else {
                    panic!("Apart fits the budget")
                };
                assert_eq!(
                    (arm.as_str(), joint, abstracted, budget),
                    ("Apart", 32, Some(8), 20)
                );
                assert!(
                    unconfirmed
                        .unwrap()
                        .state()
                        .contains("abstracted as Parity(s) = ")
                );
            });
            abstraction(settings, |o| {
                let confirmed = failure(o.check_arm("Apart"));
                assert_eq!(
                    confirmed.subject(),
                    &ObligationSubject::Arm("Apart".to_owned())
                );
                assert!(confirmed.state().contains("flag |-> TRUE"));
                assert!(!confirmed.state().contains("abstracted as"));
                let expected = Violation::NodeOutside("its field w is 9".to_owned());
                assert_eq!(confirmed.violation(), &expected);
            });
        },
    );
}

#[test]
pub fn the_last_combination_of_results_is_checked() {
    let _peak_mb = in_own_process(
        module_path!(),
        "the_last_combination_of_results_is_checked",
        || {
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            abstraction(settings.with_budget(8), |o| {
                // 8 combinations of Low's 4 results and Other's 2; the joint check needs 16.
                let Err(ObligationError::OverBudget { unconfirmed, .. }) = o.check_arm("Last")
                else {
                    panic!("Last holds")
                };
                let state = unconfirmed.unwrap().state().to_owned();
                assert!(
                    state.ends_with("abstracted as Low(s) = 3, Other(s) = 1"),
                    "{state}"
                );
            });
            abstraction(settings, |o| {
                let confirmed = failure(o.check_arm("Last"));
                assert!(
                    confirmed.state().starts_with("[x |-> 3, w |-> 1,"),
                    "{confirmed}"
                );
            });
        },
    );
}

#[test]
pub fn a_decree_past_max_vote_dec_fails_and_the_abstraction_confirms_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_decree_past_max_vote_dec_fails_and_the_abstraction_confirms_it",
        || {
            let model = synod("decree_plus_one", &[DECREE_PLUS_ONE], 3, 1, 1);
            let obligations = Obligations::new(&model, ObligationSettings::new()).unwrap();
            let joint = failure(obligations.check());
            assert_eq!(
                joint.subject(),
                &ObligationSubject::Arm("StartPolling".to_owned())
            );
            assert!(joint.event().unwrap().contains("\"StartPolling\""));
            assert_eq!(
                joint.violation(),
                &Violation::NodeOutside("its field decree is 2".to_owned())
            );
            assert_eq!(joint.location().line(), 126);
            // The abstracted arm fails with MaxVoteDec(s) = 1; the joint check reproduces it
            // and reports its own state, which is a node, not a choice of results.
            let settings = ObligationSettings::new().with_abstraction_limit(0);
            let abstracted = Obligations::new(&model, settings).unwrap();
            let confirmed = failure(abstracted.check_arm("StartPolling"));
            assert_eq!(confirmed, joint);
            assert!(!confirmed.state().contains("abstracted as"));
        },
    );
}
