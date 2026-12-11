// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The shortest list of answers that breaks what the walk found broken:
//! lists in order of length, states merged as the walk merges them, a
//! state reached again with more steps left gone on from again.

use crate::utils_tests::graph_world::{Graph, Node, Node::*};
use crate::utils_tests::toy_world::Toy;
use ultrastate_sweep::{explore, explore_cloned, replay, Bounds, ExploreError};

/// From the start (0), the list `[1]` reaches node 3 in four steps through
/// 4, 5 and 6; the longer lists `[0, 1]` and `[0, 0, 0]` reach it in two
/// and three steps through 1 and 2. From 3, two more steps reach the broken
/// node 9.
const RECONVERGING: &[Node] = &[
    Ask(&[1, 4]),
    Ask(&[2, 3]),
    Ask(&[3, 3]),
    Ask(&[7, 8]),
    Then(5),
    Then(6),
    Then(3),
    Then(9),
    End,
    Then(8),
];

#[test]
fn the_shortest_list_goes_on_from_a_state_reached_again_with_more_steps_left() {
    let graph = Graph {
        broken: &[9],
        bounds: Bounds::new().depth(5),
        ..Graph::new(RECONVERGING)
    };
    // The walk, depth first, breaks the invariant by [0, 0, 0, 0]. Breadth
    // first, [1] reaches node 3 with one step left, too few: [1, 0] is cut
    // off at the bound, which breaks no invariant. [0, 1] reaches node 3
    // again with three steps left, and [0, 1, 0] goes on to node 9.
    assert_eq!(
        replay(&graph, &[0, 0, 0, 0]).broken(),
        ["the walk never stands on a broken node"]
    );
    assert!(replay(&graph, &[1, 0]).is_cut());
    for found in [explore(&graph), explore_cloned(&graph)] {
        let Err(ExploreError::Broken { property, answers }) = found else {
            panic!("not broken: {found:?}");
        };
        assert_eq!(property, "the walk never stands on a broken node");
        assert_eq!(answers, [0, 1, 0]);
    }
}

#[test]
fn the_shortest_list_is_found_among_billions_by_merging_states() {
    // The walk, depth first, reaches the forbidden count 59 by adding 1 at
    // each of 59 steps. The shortest lists add 3 nineteen times and 2 once:
    // 3^19 lists of 19 answers lie before them, but their states, merged,
    // are a few for each count.
    let toy = Toy {
        never: Some(59),
        ..Toy::new(60)
    };
    let Err(ExploreError::Broken { property, answers }) = explore(&toy) else {
        panic!("not broken");
    };
    assert_eq!(property, "the count is never the forbidden value");
    let adds: Vec<u16> = answers.iter().map(|a| a + 1).collect();
    assert_eq!(adds.len(), 20, "{adds:?}");
    assert_eq!(adds.iter().sum::<u16>(), 59, "{adds:?}");
}
