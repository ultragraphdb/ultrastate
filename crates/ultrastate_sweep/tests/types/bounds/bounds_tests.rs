// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bounds of an exploration, set and written out.

use std::time::Duration;
use ultrastate_sweep::{Bounds, Chooser, Fault, Kind};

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
    assert_eq!((b.audit_runs(), b.audit_steps()), (4, 32));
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
        .usual(Kind::Size)
        .audit(2, 16);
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
    assert_eq!((b.audit_runs(), b.audit_steps()), (2, 16));
    assert_eq!(
        b.to_string(),
        "faults=1, orders=3, depth=40, states=500, sec=5"
    );
}

#[test]
fn a_script_of_the_bounds_gives_its_answers_within_them() {
    let b = Bounds::new().faults(1).orders(0).usual(Kind::Size);
    let script = b.script(&[1, 1]);
    assert_eq!(script.faults_left(), 1);
    assert_eq!(script.orders_left(), Some(0));
    let mut chooser = Chooser::scripted(script);
    // The size is taken as usual and not asked; the first fault fires, the
    // budget spent, and the second is answered "no" without being asked.
    let _: u64 = chooser.below(Kind::Size, 4);
    assert!(chooser.chance(Fault::new("first"), 500_000));
    assert!(!chooser.chance(Fault::new("second"), 500_000));
    let used = chooser.script().map(|s| (s.used(), s.faults_left()));
    assert_eq!(used, Some((1, 0)));
}
