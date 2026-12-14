// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ArmPairs, PairVisit};

#[test]
fn a_visit_sums_the_pairs_of_its_arms_and_keeps_its_failure() {
    let arms = vec![
        ArmPairs::new("Bump", 2, 0, 0, 4),
        ArmPairs::new("Tell", 0, 3, 8, 4),
    ];
    let visit = PairVisit::new(arms.clone(), Some("disagree"));
    assert_eq!(visit.arms(), arms.as_slice());
    assert_eq!(visit.admitted(), 13);
    assert_eq!(visit.failure(), Some(&"disagree"));
    assert_eq!(visit.into_failure(), Some("disagree"));
    let passed: PairVisit<()> = PairVisit::new(vec![ArmPairs::new("Go", u64::MAX, 0, 0, 1)], None);
    assert_eq!(passed.admitted(), u64::MAX);
    assert!(passed.failure().is_none());
}
