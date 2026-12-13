// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::ObligationSettings;

#[test]
fn settings_have_defaults_for_every_limit() {
    let settings = ObligationSettings::new(2);
    assert_eq!(settings.capacity(), 2);
    assert_eq!(settings.abstraction_limit(), 1_000_000);
    assert_eq!(settings.budget(), 200_000_000);
    assert_eq!(settings.result_limit(), 10_000);
    assert_eq!((settings.samples(), settings.seed()), (20_000, 0x5eed));
    assert!(settings.threads() >= 1);
}

#[test]
fn settings_change_one_limit_at_a_time() {
    let settings = ObligationSettings::new(1)
        .with_abstraction_limit(5)
        .with_budget(7)
        .with_result_limit(11)
        .with_samples(13, 17)
        .with_threads(3);
    assert_eq!(
        (
            settings.abstraction_limit(),
            settings.budget(),
            settings.result_limit(),
            settings.samples(),
            settings.seed(),
            settings.threads()
        ),
        (5, 7, 11, 13, 17, 3)
    );
    assert_eq!(settings.capacity(), 1);
    assert_eq!(settings.with_threads(0).threads(), 1);
}
