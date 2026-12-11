// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A receipt's counts, and a bound, written out.

use std::time::Duration;
use ultrastate_sweep::{Bound, Receipt};

#[test]
fn holds_and_displays_its_counts() {
    let receipt = Receipt::new(9, 27, 12, 4, Duration::from_millis(2_500));
    assert_eq!(receipt.states(), 9);
    assert_eq!(receipt.events(), 27);
    assert_eq!(receipt.steps(), 12);
    assert_eq!(receipt.depth(), 4);
    assert_eq!(receipt.elapsed(), Duration::from_millis(2_500));
    assert_eq!(
        receipt.to_string(),
        "states=9, events=27, steps=12, depth=4, sec=2"
    );
    assert_eq!(Receipt::default().states(), 0);
}

#[test]
fn a_bound_names_its_limit() {
    assert_eq!(Bound::States(10).to_string(), "the bound of 10 states");
    assert_eq!(Bound::Depth(3).to_string(), "the bound of depth 3");
    assert_eq!(
        Bound::Time(Duration::from_millis(100)).to_string(),
        "the time bound of 100ms"
    );
}
