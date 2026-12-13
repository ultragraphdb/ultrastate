// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{Location, ObligationFailure, ObligationSubject, Violation};

#[test]
fn a_failure_names_the_subject_the_state_and_the_event() {
    let failure = ObligationFailure::new(
        ObligationSubject::Arm("Success".to_owned()),
        Location::new("SynodPriest", 159, 8),
        "[outcome |-> -1]",
        Some("[tag |-> \"Success\"]"),
        Violation::Evaluation("boom".to_owned()),
    );
    assert_eq!(
        failure.subject(),
        &ObligationSubject::Arm("Success".to_owned())
    );
    assert_eq!(failure.location(), &Location::new("SynodPriest", 159, 8));
    assert_eq!(failure.state(), "[outcome |-> -1]");
    assert_eq!(failure.event(), Some("[tag |-> \"Success\"]"));
    assert_eq!(
        failure.violation(),
        &Violation::Evaluation("boom".to_owned())
    );
    assert_eq!(
        failure.to_string(),
        "SynodPriest.tla:159:8: the arm Success: the evaluation fails: boom\n  s = [outcome |-> -1]\n  e = [tag |-> \"Success\"]"
    );
}

#[test]
fn an_operator_failure_has_no_event() {
    let subject = ObligationSubject::Operator {
        operator: "Senders".to_owned(),
        arm: "StartPolling".to_owned(),
    };
    let location = Location::new("SynodPriest", 79, 1);
    let violation = Violation::Evaluation("x".to_owned());
    let failure = ObligationFailure::new(subject, location, "s", None, violation);
    assert_eq!(failure.event(), None);
    assert!(!failure.to_string().contains("e ="));
}
