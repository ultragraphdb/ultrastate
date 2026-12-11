// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! `eventually` properties: a path to a terminal state on which the
//! property never holds is a counterexample.

use crate::utils_tests::dgraph::DGraph;
use ultrastate_sweep::Property;

fn eventually_odd() -> Property<DGraph> {
    Property::eventually("odd", |_, s| s % 2 == 1)
}

#[test]
fn can_validate() {
    let _receipt = DGraph::with_property(eventually_odd())
        .with_path(vec![1]) // satisfied at terminal init
        .with_path(vec![2, 3]) // satisfied at nonterminal init
        .with_path(vec![2, 6, 7]) // satisfied at terminal next
        .with_path(vec![4, 9, 10]) // satisfied at nonterminal next
        .check()
        .assert_properties()
        .unwrap();
    // Each again alone, so that no state is shared.
    for path in [vec![1], vec![2, 3], vec![2, 6, 7], vec![4, 9, 10]] {
        let _alone = DGraph::with_property(eventually_odd())
            .with_path(path)
            .check()
            .assert_properties()
            .unwrap();
    }
}

#[test]
fn can_discover_counterexample() {
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 1])
            .with_path(vec![0, 2])
            .check()
            .discovery("odd")
            .unwrap()
            .into_states(),
        vec![0, 2]
    );
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 1])
            .with_path(vec![2, 4])
            .check()
            .discovery("odd")
            .unwrap()
            .into_states(),
        vec![2, 4]
    );
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 1, 4, 6])
            .with_path(vec![2, 4, 8])
            .check()
            .discovery("odd")
            .unwrap()
            .into_states(),
        // 2, 4, 6 is found first; 2, 4, 8 is as short.
        vec![2, 4, 6]
    );
}

#[test]
fn misses_a_counterexample_that_revisits_a_state() {
    // A known limitation: a path into a state already visited is not taken
    // as terminal, so these counterexamples go unreported.
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 2, 4, 2])
            .check()
            .discovery("odd"),
        None
    );
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 2, 4])
            .with_path(vec![1, 4, 6])
            .check()
            .discovery("odd"),
        None
    );
}

#[test]
fn cannot_overwrite_discovery_when_having_other_properties() {
    assert_eq!(
        DGraph::with_properties(vec![
            eventually_odd(),
            Property::always("ge_0", |_, s| *s >= 10)
        ])
        .with_path(vec![12, 14])
        .with_path(vec![12, 15])
        .check()
        .discovery("odd")
        .unwrap()
        .into_states(),
        vec![12, 14]
    );
}
