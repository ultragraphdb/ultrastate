// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A generated side's successors and initial states compared with `tla-rs`'s, as sets.

use std::sync::Arc;

use ultrastate_tla::{OracleError, StateSetComparison, Value};

use crate::utils_tests::synod_values::{Priest, ints, same, synod_oracle};

/// `<<nodes, net, votes>>` with the priests `priests`, no message and no vote.
fn cluster(priests: &[Priest; 3]) -> Arc<[Value]> {
    let oracle = synod_oracle();
    let ids = (0..3).map(Value::Int);
    let nodes = ids.clone().zip(priests.iter().map(Priest::value));
    let votes = ids.map(|p| (p, ints(&[])));
    Arc::from(vec![
        oracle.function(nodes.collect()).unwrap(),
        ints(&[]),
        oracle.function(votes.collect()).unwrap(),
    ])
}

fn initial() -> Arc<[Value]> {
    cluster(&[Priest::initial(0), Priest::initial(1), Priest::initial(2)])
}

/// The initial state with priest `p` trying his ballot.
fn tried(p: i32) -> Arc<[Value]> {
    let mut priests = [Priest::initial(0), Priest::initial(1), Priest::initial(2)];
    priests[usize::try_from(p).unwrap()] = Priest {
        last_tried: p,
        status: "trying",
        ..Priest::initial(p)
    };
    cluster(&priests)
}

fn counts(c: &StateSetComparison) -> (usize, usize, usize, usize) {
    (
        c.generated(),
        c.generated_distinct(),
        c.spec(),
        c.spec_distinct(),
    )
}

#[test]
fn the_initial_successors_agree_with_repeats_counted() {
    let oracle = synod_oracle();
    let generated = [tried(1), tried(0), tried(1)];
    let c = oracle.compare_successors(&initial(), &generated).unwrap();
    assert!(c.agrees());
    assert_eq!(counts(&c), (3, 2, 2, 2));
    assert!(c.only_generated().is_empty() && c.only_spec().is_empty());
}

/// As many states on each side, but one differs: the comparison names it on each side.
#[test]
pub fn a_different_successor_of_the_same_count_disagrees_and_names_both_sides() {
    let oracle = synod_oracle();
    let generated = [tried(0), initial()];
    let c = oracle.compare_successors(&initial(), &generated).unwrap();
    assert!(!c.agrees());
    assert_eq!(counts(&c), (2, 2, 2, 2));
    assert_eq!(c.only_generated().len(), 1);
    assert!(
        c.only_generated()[0]
            .iter()
            .zip(initial().iter())
            .all(|(a, b)| same(a, b))
    );
    assert_eq!(c.only_spec().len(), 1);
    assert!(
        c.only_spec()[0]
            .iter()
            .zip(tried(1).iter())
            .all(|(a, b)| same(a, b))
    );
}

#[test]
pub fn a_missing_successor_is_named_on_the_spec_side_only() {
    let c = synod_oracle()
        .compare_successors(&initial(), &[tried(0)])
        .unwrap();
    assert!(!c.agrees());
    assert!(c.only_generated().is_empty());
    assert_eq!(c.only_spec().len(), 1);
}

#[test]
pub fn the_initial_state_agrees_and_another_does_not() {
    let oracle = synod_oracle();
    let agreed = oracle.compare_init(&[initial()]).unwrap();
    assert!(agreed.agrees());
    assert_eq!(counts(&agreed), (1, 1, 1, 1));
    let other = oracle.compare_init(&[tried(0)]).unwrap();
    assert!(!other.agrees());
    assert_eq!(
        (other.only_generated().len(), other.only_spec().len()),
        (1, 1)
    );
}

#[test]
pub fn a_state_of_the_wrong_width_is_refused() {
    let state = initial();
    let error = synod_oracle()
        .compare_successors(&state[..2], &[])
        .unwrap_err();
    assert_eq!(
        error,
        OracleError::StateWidth {
            expected: 3,
            found: 2
        }
    );
}
