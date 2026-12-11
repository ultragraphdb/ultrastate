// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bounds of an exploration, set and written out.

use std::time::Duration;
use ultrastate_sweep::{Bounds, Kind};

#[test]
fn bounds_start_at_their_defaults() {
    let b = Bounds::default();
    assert_eq!(b, Bounds::new());
    assert_eq!(b.fault_budget(), 2);
    assert_eq!(b.order_budget(), None);
    assert_eq!(b.depth_max(), 1_000);
    assert_eq!(b.states_max(), 10_000_000);
    assert_eq!(b.time_limit(), Duration::from_secs(60));
    assert!(!b.allows_repeats());
    assert!(!b.is_usual(Kind::Pick));
    assert_eq!(
        b.to_string(),
        "faults=2, orders=any, depth=1000, states=10000000, sec=60"
    );
}

#[test]
fn each_bound_is_set_alone() {
    let b = Bounds::new()
        .faults(1)
        .orders(3)
        .depth(40)
        .states(500)
        .timeout(Duration::from_secs(5))
        .repeats_allowed()
        .usual(Kind::Size);
    assert_eq!(
        (
            b.fault_budget(),
            b.order_budget(),
            b.depth_max(),
            b.states_max()
        ),
        (1, Some(3), 40, 500)
    );
    assert_eq!(b.time_limit(), Duration::from_secs(5));
    assert!(b.allows_repeats());
    assert!(b.is_usual(Kind::Size) && !b.is_usual(Kind::Odds));
    assert_eq!(
        b.to_string(),
        "faults=1, orders=3, depth=40, states=500, sec=5"
    );
}
