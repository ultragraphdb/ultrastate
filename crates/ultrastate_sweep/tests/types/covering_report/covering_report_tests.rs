// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The report of a covering search, by its properties and as text.

use crate::utils_tests::line::Line;
use ultrastate_sweep::{CoveringReport, CoveringSearch};

fn report(end: u32, preserved: Vec<&'static str>) -> CoveringReport<u32, u32> {
    let model = Line {
        preserved,
        boundary: 9,
        ..Line::to(end)
    };
    CoveringSearch::new(model).run().unwrap()
}

#[test]
fn a_preserved_property_is_covered() {
    let text = report(2, vec!["below 3"]).to_string();
    assert_eq!(
        text,
        "kept=3, visited=3, expanded=3, events=6, steps=2, depth=2, sec=0\n\
         covered: below 3\nnot covered: none\nviolated: none"
    );
}

#[test]
fn a_property_not_preserved_is_named_as_not_covered() {
    let report = report(2, vec![]);
    assert_eq!(report.not_covered(), ["below 3"]);
    assert!(report.covered().is_empty() && report.violations().is_empty());
    assert!(report
        .to_string()
        .contains("covered: none\nnot covered: below 3\n"));
}

#[test]
fn a_violation_is_reported_once_with_its_first_path() {
    for preserved in [vec!["below 3"], vec![]] {
        let report = report(5, preserved);
        let [(name, path)] = report.violations() else {
            panic!("one violation, not {:?}", report.violations());
        };
        assert_eq!((*name, *path.last_state(), path.len()), ("below 3", 3, 3));
        assert!(report.covered().is_empty() && report.not_covered().is_empty());
        assert!(report.to_string().ends_with("violated: below 3"));
        assert_eq!(
            report.kept().len(),
            6,
            "a violation does not end the search"
        );
    }
}
