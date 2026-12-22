// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::utils_tests::raft_cases;

#[test]
fn the_counts_name_each_configuration_and_kind_of_case() {
    let counts = raft_cases().counts();
    let names: Vec<&str> = counts.iter().map(|one| one.configuration()).collect();
    assert_eq!(names, ["config/Two.cfg", "config/ThreeBuggy.cfg"]);
    let kinds: Vec<&str> = counts[0].compared().iter().map(|(kind, _)| *kind).collect();
    assert_eq!(
        kinds,
        [
            "InitNode",
            "node equality",
            "Init",
            "assumptions",
            "Step",
            "Next",
            "properties"
        ]
    );
    let count = |at: usize, kind: &str| {
        let found = counts[at]
            .compared()
            .iter()
            .find(|(known, _)| *known == kind);
        found.unwrap().1
    };
    assert_eq!((count(0, "InitNode"), count(1, "InitNode")), (2, 3));
    // Two.cfg has 48 nodes and 14 events: every pair fits under 700.
    assert_eq!(count(0, "Step"), 672);
    assert_eq!(counts[0].pairs_left_out(), Some(0));
    // ThreeBuggy.cfg has 144 nodes and 23 events: 700 of the 3,312 pairs at most.
    assert!(count(1, "Step") <= 700);
    assert_eq!(
        counts[1].pairs_left_out(),
        Some(3312 - u128::from(count(1, "Step")))
    );
    assert_eq!(count(0, "Next"), 100);
    assert_eq!(count(0, "properties"), 200);
    assert_eq!(counts[0].undefined(), 0);
}

#[test]
fn the_counts_print_on_one_line() {
    let line = raft_cases().counts()[0].to_string();
    assert!(
        line.starts_with("config/Two.cfg: InitNode 2, node equality "),
        "{line}"
    );
    assert!(
        line.contains(", Step 672, Next 100, properties 200"),
        "{line}"
    );
    assert!(line.ends_with("; pairs left out 0; undefined 0"), "{line}");
}
