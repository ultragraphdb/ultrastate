// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Explorations side by side, each on a thread with its own arena, report
//! what each reports alone.

use super::explore_tests::counts;
use crate::utils_tests::toy_world::Toy;
use ultrastate_sweep::{
    explore, explore_cloned, side_by_side, side_by_side_on, ExploreError, ExploreReport,
};

/// Toys of several goals, one of them broken.
fn toys() -> Vec<Toy> {
    let broken = Toy {
        never: Some(6),
        ..Toy::new(20)
    };
    vec![
        Toy::new(30),
        Toy::new(12),
        broken,
        Toy::new(25),
        Toy::new(7),
    ]
}

/// The counts of each report, or the error.
fn outcomes(
    found: &[Result<ExploreReport, ExploreError>],
) -> Vec<Result<[usize; 9], ExploreError>> {
    found
        .iter()
        .map(|r| r.as_ref().map(counts).map_err(Clone::clone))
        .collect()
}

#[test]
fn explorations_side_by_side_report_as_they_do_alone() {
    let toys = toys();
    let alone: Vec<_> = toys.iter().map(explore).collect();
    for threads in [1, 2, 5, 9] {
        let together = side_by_side_on(&toys, threads, explore);
        assert_eq!(outcomes(&together), outcomes(&alone), "{threads} threads");
    }
    let cloned = side_by_side(&toys, explore_cloned);
    assert_eq!(outcomes(&cloned), outcomes(&alone));
    assert!(alone[2].is_err());
}

#[test]
fn threads_that_end_hand_their_arenas_on() {
    // Each run starts threads that take over the regions the threads of
    // the run before handed back.
    let toys = toys();
    let first = outcomes(&side_by_side_on(&toys, 3, explore));
    for _ in 0..5 {
        assert_eq!(outcomes(&side_by_side_on(&toys, 3, explore)), first);
    }
}

#[test]
fn no_explorations_come_to_nothing() {
    let none: Vec<Toy> = Vec::new();
    assert!(side_by_side(&none, explore).is_empty());
}

#[test]
#[should_panic(expected = "an exploration that panics")]
fn a_panic_of_an_exploration_is_passed_on() {
    let _: Vec<()> = side_by_side_on(&[1, 2, 3], 2, |i| {
        assert_ne!(*i, 2, "an exploration that panics");
    });
}
