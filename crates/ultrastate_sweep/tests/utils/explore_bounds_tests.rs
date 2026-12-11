// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (its explorer's tests), Apache-2.0.

//! An exploration that reaches a bound fails naming it.

use crate::utils_tests::toy_world::Toy;
use std::time::Duration;
use ultrastate_sweep::{explore, explore_cloned, replay, Bound, ExploreError};

#[test]
fn a_run_longer_than_its_depth_is_cut_and_names_the_bound() {
    let toy = Toy {
        bounds: Toy::new(30).bounds.depth(4),
        ..Toy::new(30)
    };
    let Err(ExploreError::Bounded {
        bound,
        answers,
        report,
    }) = explore(&toy)
    else {
        panic!("not bounded");
    };
    assert_eq!(bound, Bound::Depth(4));
    assert_eq!(answers.len(), 4, "the shortest list into the bound");
    assert!(report.depth() <= 4, "{report}");
    let replayed = replay(&toy, &answers);
    assert!(replayed.is_cut());
    assert!(replayed.broken().is_empty());
    assert_eq!(replayed.steps(), 4);
}

#[test]
fn a_space_that_outgrows_its_bound_on_states_names_it() {
    let toy = Toy {
        endless: true,
        bounds: Toy::new(5).bounds.depth(1_000_000).states(50),
        ..Toy::new(5)
    };
    let Err(ExploreError::Bounded { bound, report, .. }) = explore(&toy) else {
        panic!("not bounded");
    };
    assert_eq!(bound, Bound::States(50));
    assert_eq!(report.states(), 50, "{report}");
    let error = explore_cloned(&toy).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("the exploration reached the bound of 50 states"),
        "{error}"
    );
}

#[test]
fn a_space_that_outlasts_its_time_names_the_bound() {
    let toy = Toy {
        endless: true,
        bounds: Toy::new(5)
            .bounds
            .depth(1_000_000)
            .timeout(Duration::from_millis(200)),
        ..Toy::new(5)
    };
    let Err(ExploreError::Bounded { bound, report, .. }) = explore(&toy) else {
        panic!("not bounded");
    };
    assert_eq!(bound, Bound::Time(Duration::from_millis(200)));
    assert!(report.states() > 0, "{report}");
}
