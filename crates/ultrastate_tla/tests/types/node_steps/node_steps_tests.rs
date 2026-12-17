// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `Step` on one node for its events, against `Oracle::step`.

use ultrastate_tla::{OracleError, Value};

use crate::utils_tests::synod_values::{Priest, event, pairs, reachable, synod_oracle};

#[test]
fn the_steps_of_a_node_are_the_oracles_steps() {
    let oracle = synod_oracle();
    for (node, event) in pairs(&reachable(40), 200) {
        let steps = oracle.steps_of(&node).unwrap();
        let expected = oracle.step(&node, &event).unwrap();
        // Asked twice, so that one event leaves nothing behind for the next.
        for _ in 0..2 {
            assert!(oracle.equal(&steps.step(&event).unwrap(), &expected));
        }
    }
}

#[test]
pub fn a_node_or_event_outside_its_set_is_an_error() {
    let oracle = synod_oracle();
    let outside = Priest {
        last_tried: 7,
        ..Priest::initial(0)
    };
    assert!(matches!(
        oracle.steps_of(&outside.value()),
        Err(OracleError::Outside { set, .. }) if set == "Node"
    ));
    let node = Priest::initial(0).value();
    let steps = oracle.steps_of(&node).unwrap();
    assert!(matches!(
        steps.step(&event("TryNewBallot", &[("b", 9)])),
        Err(OracleError::Outside { set, .. }) if set == "Event"
    ));
    assert!(matches!(
        steps.step(&Value::Int(1)),
        Err(OracleError::Evaluation { .. } | OracleError::Outside { .. })
    ));
}
