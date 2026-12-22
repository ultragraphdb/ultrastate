// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Sampler;

#[test]
fn a_sampler_draws_below_its_bound_and_repeats_for_the_same_seed() {
    let mut first = Sampler::new(7, 1);
    let mut second = first.clone();
    let drawn: Vec<u128> = (0..100).map(|_| first.below(10)).collect();
    assert!(drawn.iter().all(|value| *value < 10));
    assert!(drawn.iter().any(|value| *value != drawn[0]));
    let again: Vec<u128> = (0..100).map(|_| second.below(10)).collect();
    assert_eq!(drawn, again);
    let mut other = Sampler::new(7, 2);
    let others: Vec<u128> = (0..100).map(|_| other.below(10)).collect();
    assert_ne!(drawn, others);
}
