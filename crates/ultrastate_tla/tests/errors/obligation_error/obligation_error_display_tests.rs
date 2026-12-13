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
        Location::new("M", 9, 8),
        "s",
        Some("e"),
        Violation::NodeOutside("its field w is 9".to_owned()),
    )
}

fn at(line: usize, column: usize) -> Location {
    Location::new("M", line, column)
}

#[test]
fn each_error_names_what_stops_generation() {
    let types = SubsetError::new(Refusal::MissingDefinition("Node".to_owned()), None);
    let recursion = SubsetError::new(Refusal::Recursion("Loop".to_owned()), Some(at(5, 1)));
    let cases = [
        (
            ObligationError::Types(types),
            "the node types: TLA-core requires the definition Node".to_owned(),
        ),
        (
            ObligationError::Subset(recursion.clone()),
            format!("Step is outside TLA-core: {recursion}"),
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
        (
            ObligationError::Internal("no node 3".to_owned()),
            "the obligation check is inconsistent: no node 3".to_owned(),
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

#[test]
fn each_refusal_of_steps_shape_names_where_it_stands() {
    let cases = [
        (
            ObligationError::StepShape {
                what: "no Step".to_owned(),
                location: None,
            },
            "Step(s, e) must be a CASE over e.tag: no Step".to_owned(),
        ),
        (
            ObligationError::StepShape {
                what: "Step's body is not a CASE".to_owned(),
                location: Some(at(4, 1)),
            },
            "M.tla:4:1: Step(s, e) must be a CASE over e.tag: Step's body is not a CASE".to_owned(),
        ),
        (
            ObligationError::ArmWithoutTag {
                arm: 2,
                location: at(6, 20),
            },
            "M.tla:6:20: arm 2 of Step does not test e.tag against a string".to_owned(),
        ),
        (
            ObligationError::TagRepeated {
                tag: "Go".to_owned(),
                location: at(6, 20),
            },
            "M.tla:6:20: two arms of Step test the tag \"Go\"".to_owned(),
        ),
        (
            ObligationError::TagOutsideEvent {
                tag: "Jump".to_owned(),
                location: at(7, 20),
            },
            "M.tla:7:20: an arm of Step tests \"Jump\", which Event does not hold".to_owned(),
        ),
        (
            ObligationError::TagMissing {
                tag: "Stop".to_owned(),
                location: at(7, 10),
            },
            "M.tla:7:10: no arm of Step tests the tag \"Stop\" of Event".to_owned(),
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
    assert_eq!(
        error.to_string(),
        format!(
            "the arm Apart needs 32 evaluations jointly and 8 abstracted; the budget is 20; unconfirmed: {}",
            failure()
        )
    );
    let joint_only = ObligationError::OverBudget {
        arm: "Same".to_owned(),
        joint: 4,
        abstracted: None,
        budget: 2,
        unconfirmed: None,
    };
    assert_eq!(
        joint_only.to_string(),
        "the arm Same needs 4 evaluations jointly; the budget is 2"
    );
}

#[test]
fn too_many_results_names_the_operator_the_limit_and_the_budget() {
    let error = ObligationError::TooManyResults {
        arm: "Apart".to_owned(),
        operator: "Parity".to_owned(),
        limit: 1,
        joint: 32,
        budget: 20,
    };
    assert_eq!(
        error.to_string(),
        "the operator Parity of the arm Apart has more than 1 results, and the arm needs 32 evaluations jointly; the budget is 20"
    );
}

#[test]
fn the_read_checks_name_the_states_and_the_event() {
    let incomplete = ObligationError::ReadsIncomplete {
        arm: "Succeed".to_owned(),
        state: "a".to_owned(),
        changed: "b".to_owned(),
        event: "e".to_owned(),
    };
    assert_eq!(
        incomplete.to_string(),
        "the arm Succeed reads a field outside its read set: its result differs on\n  s = a\n  s = b\n  e = e"
    );
    let operator = ObligationError::OperatorReadsIncomplete {
        operator: "Senders".to_owned(),
        arm: "StartPolling".to_owned(),
        state: "a".to_owned(),
        changed: "b".to_owned(),
    };
    assert_eq!(
        operator.to_string(),
        "the operator Senders of the arm StartPolling reads a field outside its read set: its value differs on\n  s = a\n  s = b"
    );
    let differs = ObligationError::RewriteDiffers {
        arm: "StartPolling".to_owned(),
        state: "a".to_owned(),
        event: "e".to_owned(),
    };
    assert_eq!(
        differs.to_string(),
        "the arm StartPolling with its calls replaced differs from the arm on\n  s = a\n  e = e"
    );
}
