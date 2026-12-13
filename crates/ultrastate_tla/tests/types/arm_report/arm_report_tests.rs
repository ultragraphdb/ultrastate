// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{
    ArmReport, Location, ObligationFailure, ObligationSubject, OperatorReport, Violation,
};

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
        Location::new("M", 3, 8),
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

#[test]
fn an_arm_report_counts_the_samples_of_its_read_set_apart() {
    let report = ArmReport::new("Forget", 1, 1, Vec::new(), None);
    assert_eq!(report.samples(), 0);
    let sampled = report.with_samples(20_000);
    assert_eq!((sampled.samples(), sampled.evaluations()), (20_000, 1));
}
