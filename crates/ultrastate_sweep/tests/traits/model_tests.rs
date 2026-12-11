// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A model's next steps and states, by default from its actions.

use crate::utils_tests::dgraph::DGraph;
use crate::utils_tests::grid::{Grid, Move};
use ultrastate_sweep::Model;

#[test]
fn next_steps_pair_each_action_with_its_next_state() {
    let grid = Grid { side: 1 };
    assert_eq!(
        grid.next_steps(&(0, 0)),
        vec![(Move::Right, (1, 0)), (Move::Up, (0, 1))],
        "the wait has no next state"
    );
    assert_eq!(grid.next_states(&(0, 0)), vec![(1, 0), (0, 1)]);
}

#[test]
fn every_state_lies_within_the_default_boundary() {
    let graph = DGraph::with_properties(Vec::new()).with_path(vec![0, 1]);
    assert!(graph.within_boundary(&200));
    assert!(graph.properties().is_empty());
}
