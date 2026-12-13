// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ArmReport, ObligationFailure, ObligationSubject, OperatorReport, Violation};

#[test]
fn an_arm_report_is_abstracted_when_it_lists_operators() {
    let joint = ArmReport::new("Forget", 1, 1, Vec::new(), None);
    assert_eq!(
        (joint.tag(), joint.joint(), joint.evaluations()),
        ("Forget", 1, 1)
    );
    assert!(!joint.is_abstracted() && joint.spurious().is_none() && joint.operators().is_empty());
    let spurious = ObligationFailure::new(
        ObligationSubject::Arm("Same".to_owned()),
        "s",
        Some("e"),
        Violation::NodeOutside("x".to_owned()),
    );
    let operator = OperatorReport::new("Low", Vec::new(), 4, 4);
    let abstracted = ArmReport::new("Same", 4, 28, vec![operator], Some(spurious.clone()));
    assert!(abstracted.is_abstracted());
    assert_eq!(abstracted.spurious(), Some(&spurious));
    assert_eq!(abstracted.operators()[0].operator(), "Low");
}
