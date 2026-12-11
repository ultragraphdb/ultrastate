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
use ultrastate_sweep::{Model, Property};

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
fn misses_a_counterexample_on_a_cycle() {
    // A known limitation: a path that comes back to a state it passed with
    // the same properties unsatisfied ends there, and is not taken as
    // terminal; 0, 2, 4, 2, 4, ... never satisfies "odd".
    for checker in [
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 2, 4, 2])
            .check(),
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 2, 4, 2])
            .checker()
            .spawn_dfs()
            .join(),
    ] {
        assert_eq!(checker.discovery("odd"), None);
        assert_eq!(checker.outcome().unwrap().states(), 3);
    }
}

#[test]
fn finds_a_counterexample_where_two_paths_meet() {
    // 0 -> 1 -> 3 and 0 -> 2 -> 3, eventually "is 1": the path through 2
    // reaches 3 with the property unsatisfied, after the path through 1
    // reached it satisfied.
    let model = || {
        DGraph::with_property(Property::eventually("is 1", |_, s| *s == 1))
            .with_path(vec![0, 1, 3])
            .with_path(vec![0, 2, 3])
    };
    for checker in [
        model().check(),
        model().checker().spawn_dfs().join(),
        model().checker().threads(4).spawn_bfs().join(),
        model().checker().threads(4).spawn_dfs().join(),
    ] {
        assert_eq!(
            checker.discovery("is 1").unwrap().into_states(),
            vec![0, 2, 3]
        );
        // 3 is visited twice: once with "is 1" satisfied, once without.
        assert_eq!(checker.outcome().unwrap().states(), 5);
        checker.assert_discovery("is 1", &[2, 3]).unwrap();
    }
}

#[test]
fn finds_a_counterexample_through_a_state_another_path_satisfied() {
    // 1, 4, 6 satisfies "odd" at 1; 0, 2, 4, 6 never does.
    assert_eq!(
        DGraph::with_property(eventually_odd())
            .with_path(vec![0, 2, 4])
            .with_path(vec![1, 4, 6])
            .check()
            .discovery("odd")
            .unwrap()
            .into_states(),
        vec![0, 2, 4, 6]
    );
}

#[test]
fn a_property_satisfied_at_the_start_counts_each_state_once() {
    // "is 0" holds in the only initial state, so every path has it
    // satisfied: 3 is one state, as without the property.
    let checker = DGraph::with_property(Property::eventually("is 0", |_, s| *s == 0))
        .with_path(vec![0, 1, 3])
        .with_path(vec![0, 2, 3])
        .check();
    assert_eq!(checker.assert_properties().unwrap().states(), 4);
}

#[test]
fn finds_a_counterexample_ending_at_the_depth_bound() {
    // 2, at depth 1, has no next state: the path 0, 2 ends there.
    let checker = DGraph::with_property(eventually_odd())
        .with_path(vec![0, 2])
        .checker()
        .max_depth(1)
        .spawn_bfs()
        .join();
    assert_eq!(checker.outcome().unwrap().states(), 2);
    assert_eq!(checker.discovery("odd").unwrap().into_states(), vec![0, 2]);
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
