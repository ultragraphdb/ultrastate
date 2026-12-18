// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Counterexamples to `eventually` properties: paths that end at a terminal state or loop.

use crate::utils_tests::arrows::Arrows;
use ultrastate_sweep::{Model, Property};

/// "odd" on `walks`.
fn odd(walks: &[&[u8]]) -> Arrows {
    let property = Property::eventually("odd", |_, s: &u8| s % 2 == 1);
    walks
        .iter()
        .fold(Arrows::new(vec![property]), |arrows, walk| {
            arrows.walk(walk)
        })
}

/// The states of the counterexample to "odd" on `walks`, found breadth first.
fn counterexample(walks: &[&[u8]]) -> Option<Vec<u8>> {
    Some(odd(walks).check().discovery("odd")?.into_states())
}

#[test]
fn no_counterexample_where_every_behaviour_reaches_an_odd_state() {
    for walks in [&[&[1][..]][..], &[&[2, 3]], &[&[2, 6, 7]], &[&[4, 9, 10]]] {
        assert_eq!(counterexample(walks), None, "{walks:?}");
    }
    let all: &[&[u8]] = &[&[1], &[2, 3], &[2, 6, 7], &[4, 9, 10]];
    assert_eq!(odd(all).check().assert_properties().unwrap().states(), 8);
}

#[test]
fn a_terminal_state_ends_a_counterexample() {
    assert_eq!(counterexample(&[&[0, 1], &[0, 2]]), Some(vec![0, 2]));
    assert_eq!(counterexample(&[&[0, 1], &[2, 4]]), Some(vec![2, 4]));
    // 2, 4, 6 is found before 2, 4, 8, which is as long.
    assert_eq!(
        counterexample(&[&[0, 1, 4, 6], &[2, 4, 8]]),
        Some(vec![2, 4, 6])
    );
}

#[test]
fn a_loop_ends_a_counterexample() {
    let arrows = || odd(&[&[0, 2, 4, 2]]);
    for checker in [arrows().check(), arrows().checker().spawn_dfs().join()] {
        let found = checker.discovery("odd").unwrap();
        assert_eq!(found.loop_start(), Some(1));
        assert_eq!(found.into_states(), vec![0, 2, 4, 2]);
        assert_eq!(checker.outcome().unwrap().states(), 3);
        assert_eq!(checker.assert_discovery("odd", &[2, 4, 2]), Ok(()));
    }
    let found = odd(&[&[0, 2, 2]]).check().discovery("odd").unwrap();
    assert_eq!(found.loop_start(), Some(1));
    assert_eq!(found.into_states(), vec![0, 2, 2]);
}

#[test]
fn a_loop_that_passes_an_odd_state_or_follows_one_is_no_counterexample() {
    assert_eq!(counterexample(&[&[0, 2, 3, 0]]), None);
    assert_eq!(counterexample(&[&[1, 2, 4, 2]]), None);
}

#[test]
fn a_state_reached_by_two_paths_is_one_state_and_still_ends_a_counterexample() {
    // At 3, the path through 1 has held "at 1", the path through 2 has not.
    let arrows = || {
        Arrows::new(vec![Property::eventually("at 1", |_, s| *s == 1)])
            .walk(&[0, 1, 3])
            .walk(&[0, 2, 3])
    };
    for checker in [
        arrows().check(),
        arrows().checker().spawn_dfs().join(),
        arrows().checker().threads(4).spawn_bfs().join(),
        arrows().checker().threads(4).spawn_dfs().join(),
    ] {
        assert_eq!(
            checker.discovery("at 1").unwrap().into_states(),
            vec![0, 2, 3]
        );
        assert_eq!(checker.outcome().unwrap().states(), 4);
        assert_eq!(checker.assert_discovery("at 1", &[2, 3]), Ok(()));
    }
}

#[test]
fn a_state_an_odd_path_passed_ends_an_even_path_as_well() {
    assert_eq!(
        counterexample(&[&[0, 2, 4], &[1, 4, 6]]),
        Some(vec![0, 2, 4, 6])
    );
}

#[test]
fn a_state_at_the_depth_bound_without_next_state_is_terminal() {
    let checker = odd(&[&[0, 2]]).checker().max_depth(1).spawn_bfs().join();
    assert_eq!(checker.outcome().unwrap().states(), 2);
    assert_eq!(checker.discovery("odd").unwrap().into_states(), vec![0, 2]);
}

#[test]
fn another_property_does_not_change_the_counterexample() {
    let checker = Arrows::new(vec![
        Property::eventually("odd", |_, s| s % 2 == 1),
        Property::always("from 10", |_, s| *s >= 10),
    ])
    .walk(&[12, 14])
    .walk(&[12, 15])
    .check();
    assert_eq!(
        checker.discovery("odd").unwrap().into_states(),
        vec![12, 14]
    );
}
