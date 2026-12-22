// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The committed model searched, and the search held to a full exploration.

use raft_check::RaftClusterModel;
use raft_cover::{Comparison, RaftCovering};
use ultrastate_sweep::{CoveringSearch, Model};

const CLAIMS: [&str; 5] = [
    "ElectionSafety",
    "LogMatching",
    "LeaderCompleteness",
    "AppliedCommitted",
    "StateMachineSafety",
];

#[test]
fn the_generated_model_evaluates_every_state_claim() {
    // The generator leaves out a claim it cannot translate, and does not fail.
    let model = RaftClusterModel::default();
    let names: Vec<_> = model.properties().iter().map(|p| p.name()).collect();
    assert_eq!(names, CLAIMS);
    let searched: Vec<_> = RaftCovering::default()
        .properties()
        .iter()
        .map(|p| p.name())
        .collect();
    assert_eq!(searched, CLAIMS);
}

#[test]
fn the_search_covers_every_reachable_state() {
    let report = CoveringSearch::new(RaftCovering::default()).run().unwrap();
    assert!(report.violations().is_empty());
    assert_eq!(report.not_covered(), ["AppliedCommitted"]);
    assert_eq!(report.covered().len(), 4);
    let comparison = Comparison::of(RaftCovering::default(), report.kept(), 4).unwrap();
    assert!(comparison.agrees(), "{comparison}");
    assert_eq!(comparison.reachable(), 403_101);
    assert!(report.kept().len() < 10_000, "{report}");
}
