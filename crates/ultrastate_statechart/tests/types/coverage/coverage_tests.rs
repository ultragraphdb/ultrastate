// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Coverage`.

use std::path::PathBuf;
use ultrastate_statechart::{Cover, Coverage, Graph};

const ONE: Graph<2> = Graph::<2>::new().top("s", "").place("s", "").checked();

/// The models a coverage run handed `args` runs, of `a` and `b`.
fn ran(args: &[&str]) -> Vec<&'static str> {
    let cover = Cover::<2, 0>::new(|_| "SIG");
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("chart_edges");
    let mut run =
        Coverage::new("one", &ONE, &cover, dir).only(args.iter().map(ToString::to_string));
    ["a", "b"]
        .into_iter()
        .filter(|m| run.model(m, &[], || {}).is_some())
        .collect()
}

#[test]
fn a_coverage_run_passes_over_the_harness_options_and_their_values() {
    assert_eq!(ran(&[]), ["a", "b"]);
    assert_eq!(ran(&["b"]), ["b"]);
    // The shuffle's seed is the option's value, not a model's name.
    assert_eq!(ran(&["--shuffle", "--shuffle-seed", "42"]), ["a", "b"]);
    // A value that reads as an option takes no value of its own.
    assert_eq!(ran(&["--skip", "--format", "a"]), ["a"]);
    assert_eq!(ran(&["--format=terse", "b"]), ["b"]);
}
