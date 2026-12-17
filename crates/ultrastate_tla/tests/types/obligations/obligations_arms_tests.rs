// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The arms' tags and `Step`'s shape, each refused with where it stands.

use ultrastate_tla::{Location, ObligationError, ObligationSettings, Obligations};

use crate::utils_tests::process::{fixture_model, in_own_process};

/// The error `Obligations::new` gives for the fixture `name`.
fn refusal(name: &str) -> ObligationError {
    let model = fixture_model(name);
    match Obligations::new(&model, ObligationSettings::new()) {
        Err(error) => error,
        Ok(_) => panic!("{name} was accepted"),
    }
}

/// Runs the case `name` in its own process, requiring the fixture `fixture` to give
/// `expected`.
fn refused(name: &str, fixture: &'static str, expected: &ObligationError) {
    let _peak_mb = in_own_process(module_path!(), name, || {
        assert_eq!(&refusal(fixture), expected);
    });
}

fn step_shape(what: &str, location: Option<Location>) -> ObligationError {
    ObligationError::StepShape {
        what: what.to_owned(),
        location,
    }
}

#[test]
pub fn a_tag_without_an_arm_is_named_where_event_declares_it() {
    let expected = ObligationError::TagMissing {
        tag: "Stop".to_owned(),
        location: Location::new("ObligationBase", 7, 10),
    };
    refused(
        "a_tag_without_an_arm_is_named_where_event_declares_it",
        "TagMissing",
        &expected,
    );
}

#[test]
pub fn a_tag_two_arms_test_is_named_at_the_second() {
    let expected = ObligationError::TagRepeated {
        tag: "Go".to_owned(),
        location: Location::new("TagRepeated", 6, 20),
    };
    refused(
        "a_tag_two_arms_test_is_named_at_the_second",
        "TagRepeated",
        &expected,
    );
}

#[test]
pub fn a_tag_outside_event_is_named_at_its_arm() {
    let expected = ObligationError::TagOutsideEvent {
        tag: "Jump".to_owned(),
        location: Location::new("TagOutsideEvent", 7, 20),
    };
    refused(
        "a_tag_outside_event_is_named_at_its_arm",
        "TagOutsideEvent",
        &expected,
    );
}

#[test]
pub fn an_arm_that_tests_no_literal_tag_is_named_with_its_place() {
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
pub fn an_other_arm_counts_as_an_arm_without_a_tag() {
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
    let location = Location::new("NotCase", 4, 1);
    let expected = step_shape("Step's body is not a CASE", Some(location));
    refused("a_step_that_is_not_a_case_is_refused", "NotCase", &expected);
}

#[test]
fn a_step_of_one_parameter_is_refused() {
    let location = Location::new("OneParameter", 4, 1);
    let expected = step_shape("Step does not take two parameters", Some(location));
    refused(
        "a_step_of_one_parameter_is_refused",
        "OneParameter",
        &expected,
    );
}

#[test]
fn a_missing_step_is_refused() {
    let expected = step_shape("there is no definition Step", None);
    refused("a_missing_step_is_refused", "NoStep", &expected);
}

#[test]
fn a_step_function_is_refused() {
    let location = Location::new("StepFunction", 4, 1);
    let expected = step_shape("Step is a function definition", Some(location));
    refused("a_step_function_is_refused", "StepFunction", &expected);
}
