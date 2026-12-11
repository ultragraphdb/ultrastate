// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a scenario sees, bit by bit, and what the explorer makes of it.

use crate::utils_tests::graph_world::{Graph, Node::*};
use ultrastate_sweep::{explore, Seen, SEEN_MOST};

#[test]
fn seen_holds_its_bits() {
    let seen = Seen::new().broken(0).broken(15).reached(3).settled(true);
    assert_eq!(seen.broken_bits(), 0b1000_0000_0000_0001);
    assert_eq!(seen.reached_bits(), 0b1000);
    assert!(seen.is_settled());
    assert!(!seen.is_cut() && !seen.is_cycle());
    assert_eq!(Seen::default(), Seen::new());
    assert!(!Seen::new().settled(false).is_settled());
}

#[test]
#[should_panic(expected = "invariant 16: at most 16")]
fn an_invariant_beyond_the_most_is_refused() {
    assert_eq!(Seen::new().broken(SEEN_MOST).broken_bits(), 0);
}

#[test]
#[should_panic(expected = "case 16: at most 16")]
fn a_case_beyond_the_most_is_refused() {
    assert_eq!(Seen::new().reached(SEEN_MOST).reached_bits(), 0);
}

#[test]
fn a_case_seen_at_quiet_points_in_a_row_is_reached() {
    // No decision between nodes 1 and 2: what both show is one state's.
    let graph = Graph {
        reached: &[1, 2],
        ..Graph::new(&[Then(1), Then(2), End])
    };
    let report = explore(&graph).unwrap();
    assert_eq!((report.states(), report.depth()), (1, 2));
}
