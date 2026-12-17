// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use ultrastate_tla::{OracleError, Value, ValueKey};

use crate::utils_tests::synod_values::{Priest, ints, same, synod_oracle};

/// `<<nodes, net, votes>>` with the priests `priests`, no message and no vote.
fn cluster(priests: &[Priest]) -> Vec<Value> {
    let oracle = synod_oracle();
    let ids = (0..3).map(Value::Int);
    let nodes = ids.clone().zip(priests.iter().map(Priest::value));
    let votes = ids.map(|p| (p, ints(&[])));
    vec![
        oracle.function(nodes.collect()).unwrap(),
        ints(&[]),
        oracle.function(votes.collect()).unwrap(),
    ]
}

fn initial() -> Vec<Value> {
    cluster(&[Priest::initial(0), Priest::initial(1), Priest::initial(2)])
}

#[expect(
    clippy::mutable_key_type,
    reason = "a ValueKey hashes by a fingerprint fixed when it is built"
)]
fn distinct(states: &[std::sync::Arc<[Value]>]) -> usize {
    let keys: HashSet<ValueKey> = states
        .iter()
        .map(|state| ValueKey::new(Value::tuple(state.to_vec())).unwrap())
        .collect();
    keys.len()
}

#[test]
fn the_variables_are_in_declaration_order() {
    assert_eq!(synod_oracle().variables(), ["nodes", "net", "votes"]);
}

#[test]
fn init_has_one_state_of_initial_priests() {
    let states = synod_oracle().init_states().unwrap();
    assert_eq!(states.len(), 1);
    for (value, expected) in states[0].iter().zip(initial()) {
        assert!(same(value, &expected), "{value}");
    }
}

/// From the initial state only an owner's `TryNewBallot` changes a priest: ballot 0 for
/// priest 0 and ballot 1 for priest 1. Every other local event is disabled or, as `Forget`,
/// changes nothing, and the network is empty.
#[test]
fn the_initial_state_has_two_successors() {
    let oracle = synod_oracle();
    let successors = oracle.successors(&initial()).unwrap();
    assert_eq!((successors.len(), distinct(&successors)), (2, 2));
    let tried = |p: i32| Priest {
        last_tried: p,
        status: "trying",
        ..Priest::initial(p)
    };
    let expected = [
        cluster(&[tried(0), Priest::initial(1), Priest::initial(2)]),
        cluster(&[Priest::initial(0), tried(1), Priest::initial(2)]),
    ];
    for state in &expected {
        let found = successors
            .iter()
            .any(|s| s.iter().zip(state).all(|(a, b)| same(a, b)));
        assert!(found, "{state:?}");
    }
}

/// Priest 0 trying ballot 0 sends `NextBallot` to each of 3 priests, or forgets; priest 1 may
/// still try ballot 1: 5 successors.
#[test]
fn a_trying_priest_has_five_successors() {
    let trying = Priest {
        last_tried: 0,
        status: "trying",
        ..Priest::initial(0)
    };
    let state = cluster(&[trying, Priest::initial(1), Priest::initial(2)]);
    let successors = synod_oracle().successors(&state).unwrap();
    assert_eq!((successors.len(), distinct(&successors)), (5, 5));
}

#[test]
fn a_state_of_the_wrong_width_is_refused() {
    let state = initial();
    assert_eq!(
        synod_oracle().successors(&state[..2]).unwrap_err(),
        OracleError::StateWidth {
            expected: 3,
            found: 2
        }
    );
}

#[test]
pub fn a_malformed_state_names_next_and_the_state() {
    let mut state = initial();
    state[0] = Value::Int(5);
    let error = synod_oracle().successors(&state).unwrap_err();
    let OracleError::Evaluation {
        definition,
        arguments,
        ..
    } = &error
    else {
        panic!("{error}")
    };
    assert_eq!(definition, "Next");
    assert_eq!(arguments[0], "5");
    assert_eq!(arguments.len(), 3);
}
