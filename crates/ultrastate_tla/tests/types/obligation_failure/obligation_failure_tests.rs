// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ObligationFailure, ObligationSubject, Violation};

#[test]
fn a_failure_names_the_subject_the_state_and_the_event() {
    let failure = ObligationFailure::new(
        ObligationSubject::Arm("Success".to_owned()),
        "[outcome |-> -1]",
        Some("[tag |-> \"Success\"]"),
        Violation::Evaluation("boom".to_owned()),
    );
    assert_eq!(
        failure.subject(),
        &ObligationSubject::Arm("Success".to_owned())
    );
    assert_eq!(failure.state(), "[outcome |-> -1]");
    assert_eq!(failure.event(), Some("[tag |-> \"Success\"]"));
    assert_eq!(
        failure.violation(),
        &Violation::Evaluation("boom".to_owned())
    );
    assert_eq!(
        failure.to_string(),
        "the arm Success: the evaluation fails: boom\n  s = [outcome |-> -1]\n  e = [tag |-> \"Success\"]"
    );
}

#[test]
fn an_operator_failure_has_no_event() {
    let subject = ObligationSubject::Operator {
        operator: "Senders".to_owned(),
        arm: "StartPolling".to_owned(),
    };
    let failure = ObligationFailure::new(subject, "s", None, Violation::Evaluation("x".to_owned()));
    assert_eq!(failure.event(), None);
    assert!(!failure.to_string().contains("e ="));
}
