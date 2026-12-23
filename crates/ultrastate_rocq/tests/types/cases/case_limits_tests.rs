// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_rocq::CaseLimits;

#[test]
fn the_default_limits_are_those_of_the_design() {
    let limits = CaseLimits::default();
    assert_eq!((limits.pairs(), limits.states()), (40_000, 2_000));
    assert_eq!(limits.seed(), CaseLimits::default().seed());
}

#[test]
fn limits_hold_what_they_are_given() {
    let limits = CaseLimits::new(3, 4, 5);
    assert_eq!((limits.pairs(), limits.states(), limits.seed()), (3, 4, 5));
}
