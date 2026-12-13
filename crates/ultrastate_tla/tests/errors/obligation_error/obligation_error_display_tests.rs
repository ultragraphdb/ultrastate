// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{
    Location, ObligationError, ObligationFailure, ObligationSubject, Refusal, SubsetError,
    Violation,
};

fn failure() -> ObligationFailure {
    ObligationFailure::new(
        ObligationSubject::Arm("Apart".to_owned()),
        "s",
        Some("e"),
        Violation::NodeOutside("its field w is 9".to_owned()),
    )
}

#[test]
fn each_error_names_what_stops_generation() {
    let types = SubsetError::new(Refusal::MissingDefinition("Node".to_owned()), None);
    let cases = [
        (
            ObligationError::Types(types),
            "the node types: TLA-core requires the definition Node".to_owned(),
        ),
        (
            ObligationError::StepShape("no Step".to_owned()),
            "Step(s, e) must be a CASE over e.tag: no Step".to_owned(),
        ),
        (
            ObligationError::ArmWithoutTag {
                arm: 2,
                location: Location::new("M", 6, 20),
            },
            "M.tla:6:20: arm 2 of Step does not test e.tag against a string".to_owned(),
        ),
        (
            ObligationError::TagRepeated("Go".to_owned()),
            "two arms of Step test the tag \"Go\"".to_owned(),
        ),
        (
            ObligationError::TagOutsideEvent("Jump".to_owned()),
            "an arm of Step tests \"Jump\", which Event does not hold".to_owned(),
        ),
        (
            ObligationError::TagMissing("Stop".to_owned()),
            "no arm of Step tests the tag \"Stop\" of Event".to_owned(),
        ),
        (
            ObligationError::Failed(Box::new(failure())),
            failure().to_string(),
        ),
        (
            ObligationError::UnknownArm("Jump".to_owned()),
            "no arm of Step tests the tag \"Jump\"".to_owned(),
        ),
        (
            ObligationError::UnknownField("height".to_owned()),
            "Node has no field height".to_owned(),
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn an_over_budget_error_names_the_products_and_the_unconfirmed_failure() {
    let error = ObligationError::OverBudget {
        arm: "Apart".to_owned(),
        joint: 32,
        abstracted: Some(8),
        budget: 20,
        unconfirmed: Some(Box::new(failure())),
    };
    let text = error.to_string();
    assert!(text.starts_with(
        "the arm Apart needs 32 evaluations jointly and 8 abstracted; the budget is 20; unconfirmed: the arm Apart"
    ));
}

#[test]
fn the_read_checks_name_the_states_and_the_event() {
    let incomplete = ObligationError::ReadsIncomplete {
        arm: "Succeed".to_owned(),
        state: "a".to_owned(),
        changed: "b".to_owned(),
        event: "e".to_owned(),
    };
    assert!(
        incomplete
            .to_string()
            .ends_with("on\n  s = a\n  s = b\n  e = e")
    );
    let differs = ObligationError::RewriteDiffers {
        arm: "StartPolling".to_owned(),
        state: "a".to_owned(),
        event: "e".to_owned(),
    };
    assert!(
        differs
            .to_string()
            .starts_with("the arm StartPolling with its calls replaced")
    );
}
