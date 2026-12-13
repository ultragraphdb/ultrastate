// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The fixtures for the arms' tags, `Step`'s shape, the outbox and the abstraction.

use ultrastate_tla::{
    Location, ObligationError, ObligationSettings, ObligationSubject, Obligations, Violation,
};

use crate::process::{failure, fixture_model, in_own_process};

/// The error `Obligations::new` gives for the fixture `name`.
fn refusal(name: &str) -> ObligationError {
    let model = fixture_model(name);
    match Obligations::new(&model, ObligationSettings::new(1)) {
        Err(error) => error,
        Ok(_) => panic!("{name} was accepted"),
    }
}

/// Runs the case `name` in its own process, requiring the fixture of the same name to give
/// `expected`.
fn refused(name: &str, fixture: &'static str, expected: &ObligationError) {
    let _peak_mb = in_own_process(module_path!(), name, || {
        assert_eq!(&refusal(fixture), expected);
    });
}

fn step_shape(what: &str) -> ObligationError {
    ObligationError::StepShape(what.to_owned())
}

#[test]
fn a_tag_without_an_arm_is_named() {
    let expected = ObligationError::TagMissing("Stop".to_owned());
    refused("a_tag_without_an_arm_is_named", "TagMissing", &expected);
}

#[test]
fn a_tag_two_arms_test_is_named() {
    let expected = ObligationError::TagRepeated("Go".to_owned());
    refused("a_tag_two_arms_test_is_named", "TagRepeated", &expected);
}

#[test]
fn a_tag_outside_event_is_named() {
    let expected = ObligationError::TagOutsideEvent("Jump".to_owned());
    refused("a_tag_outside_event_is_named", "TagOutsideEvent", &expected);
}

#[test]
fn an_arm_that_tests_no_literal_tag_is_named_with_its_place() {
    // Arm 1 writes the literal first, which counts as a tag.
    let location = Location::new("ArmWithoutTag", 6, 20);
    let expected = ObligationError::ArmWithoutTag { arm: 2, location };
    refused(
        "an_arm_that_tests_no_literal_tag_is_named_with_its_place",
        "ArmWithoutTag",
        &expected,
    );
}

#[test]
fn an_other_arm_counts_as_an_arm_without_a_tag() {
    let location = Location::new("OtherArm", 7, 29);
    let expected = ObligationError::ArmWithoutTag { arm: 4, location };
    refused(
        "an_other_arm_counts_as_an_arm_without_a_tag",
        "OtherArm",
        &expected,
    );
}

#[test]
fn a_step_that_is_not_a_case_is_refused() {
    let expected = step_shape("Step's body is not a CASE");
    refused("a_step_that_is_not_a_case_is_refused", "NotCase", &expected);
}

#[test]
fn a_step_of_one_parameter_is_refused() {
    let expected = step_shape("Step does not take two parameters");
    refused(
        "a_step_of_one_parameter_is_refused",
        "OneParameter",
        &expected,
    );
}

#[test]
fn a_missing_step_is_refused() {
    let expected = step_shape("there is no definition Step");
    refused("a_missing_step_is_refused", "NoStep", &expected);
}

#[test]
fn a_step_function_is_refused() {
    let expected = step_shape("Step is a function definition");
    refused("a_step_function_is_refused", "StepFunction", &expected);
}

/// The obligations of the abstraction fixture with `settings`.
fn abstraction(settings: ObligationSettings, body: impl FnOnce(&Obligations<'_>)) {
    let model = fixture_model("ObligationAbstraction");
    body(&Obligations::new(&model, settings).unwrap());
}

#[test]
fn a_spurious_failure_of_the_abstraction_is_refuted_jointly() {
    let _peak_mb = in_own_process(
        module_path!(),
        "a_spurious_failure_of_the_abstraction_is_refuted_jointly",
        || {
            abstraction(ObligationSettings::new(1).with_abstraction_limit(0), |o| {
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
            abstraction(ObligationSettings::new(1), |o| {
                let report = o.check_arm("Same").unwrap();
                assert!(!report.is_abstracted() && report.spurious().is_none());
            });
        },
    );
}

#[test]
fn an_abstracted_failure_is_reported_only_once_the_joint_check_reproduces_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_abstracted_failure_is_reported_only_once_the_joint_check_reproduces_it",
        || {
            let settings = ObligationSettings::new(1).with_abstraction_limit(0);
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
fn an_arm_that_fits_no_check_names_its_products() {
    let _peak_mb = in_own_process(
        module_path!(),
        "an_arm_that_fits_no_check_names_its_products",
        || {
            // Jointly, without operators to abstract, past the budget.
            abstraction(ObligationSettings::new(1).with_budget(2), |o| {
                let error = o.check_arm("Same").unwrap_err();
                let expected = "the arm Same needs 4 evaluations jointly; the budget is 2";
                assert_eq!(error.to_string(), expected);
            });
            // An operator's own check past the budget.
            let settings = ObligationSettings::new(1).with_abstraction_limit(0);
            abstraction(settings.with_budget(3), |o| {
                let Err(ObligationError::OverBudget { abstracted, .. }) = o.check_arm("Same")
                else {
                    panic!("Same fits the budget")
                };
                assert_eq!(abstracted, Some(4));
            });
            // The abstracted arm past the budget, the joint check within it.
            abstraction(settings.with_budget(10), |o| {
                let report = o.check_arm("Same").unwrap();
                assert!(!report.is_abstracted());
                assert_eq!(report.evaluations(), 4);
            });
        },
    );
}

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
