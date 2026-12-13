// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ArmReport, ObligationReport};

#[test]
fn a_report_sums_its_arms_and_finds_one_by_tag() {
    let report = ObligationReport::new(vec![
        ArmReport::new("Go", 2, 2, Vec::new(), None),
        ArmReport::new("Stop", 3, 3, Vec::new(), None),
    ]);
    assert_eq!(report.arms().len(), 2);
    assert_eq!(report.evaluations(), 5);
    assert_eq!(report.arm("Stop").map(ArmReport::joint), Some(3));
    assert!(report.arm("Jump").is_none());
}
