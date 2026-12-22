// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The bounds, the counts and the refusals of a covering search.

use crate::utils_tests::line::Line;
use crate::utils_tests::post::{Flaw, Post};
use std::time::Duration;
use ultrastate_sweep::{Bound, CoveringSearch, Expectation, SweepError};

#[test]
fn the_counts_of_a_line() {
    let report = CoveringSearch::new(Line {
        boundary: 2,
        ..Line::to(9)
    })
    .run()
    .unwrap();
    assert_eq!(report.kept(), [0, 1, 2]);
    assert_eq!((report.visited(), report.expanded()), (3, 3));
    let receipt = report.receipt();
    // Each state offers two actions; those from 0 and 1 lead to a state within the boundary.
    assert_eq!(
        (receipt.events(), receipt.steps(), receipt.depth()),
        (6, 2, 2)
    );
    assert_eq!(report.covered(), ["below 3"]);
}

#[test]
fn a_state_overtaken_is_not_expanded() {
    let overtaken = (0..300).any(|seed| {
        let report = CoveringSearch::new(Post::new(seed, Flaw::None))
            .run()
            .unwrap();
        assert!(
            report.kept().len() <= report.expanded(),
            "every kept state is expanded"
        );
        report.expanded() < report.visited()
    });
    assert!(overtaken);
}

#[test]
fn the_state_bound_ends_a_search_only_with_states_left() {
    let search = |most| CoveringSearch::new(Line::to(2)).max_states(most).run();
    // 0, 1, 2 and 1,000.
    assert_eq!(search(4).unwrap().visited(), 4);
    let Err(SweepError::Bounded { bound, receipt }) = search(3) else {
        panic!("the search must end at its bound");
    };
    assert_eq!((bound, receipt.states()), (Bound::States(3), 3));
}

#[test]
fn the_time_bound_ends_a_search() {
    let search = |time| CoveringSearch::new(Line::to(2)).timeout(time).run();
    assert!(search(Duration::from_secs(3_600)).is_ok());
    let Err(SweepError::Bounded { bound, receipt }) = search(Duration::ZERO) else {
        panic!("the search must end at its bound");
    };
    assert_eq!((bound, receipt.states()), (Bound::Time(Duration::ZERO), 2));
}

#[test]
fn a_property_that_is_not_always_is_refused() {
    for expectation in [Expectation::Sometimes, Expectation::Eventually] {
        let model = Line {
            expectation,
            ..Line::to(2)
        };
        let error = CoveringSearch::new(model).run().unwrap_err();
        let property = "below 3";
        assert_eq!(error, SweepError::NotCoverable { property });
    }
}

#[test]
fn fairness_is_refused() {
    let model = Line {
        fair: true,
        ..Line::to(2)
    };
    let error = CoveringSearch::new(model).run().unwrap_err();
    assert_eq!(error, SweepError::FairnessUnderCovering);
}

#[test]
fn a_preserved_name_the_model_lacks_is_refused() {
    let model = Line {
        preserved: vec!["below 3", "below 4"],
        ..Line::to(2)
    };
    let error = CoveringSearch::new(model).run().unwrap_err();
    let property = "below 4";
    assert_eq!(error, SweepError::UnknownProperty { property });
}
