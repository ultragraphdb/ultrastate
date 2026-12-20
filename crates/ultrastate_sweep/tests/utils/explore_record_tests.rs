// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The merge audit of worlds compared by behaviour, against the walk's
//! record of what each answer led to: where it passes with no world built
//! again, where no audit is due, and where the record does not settle it.

use crate::utils_tests::graph_world::{Graph, Node};
use crate::utils_tests::toy_world::{Compared, Toy};
use ultrastate_sweep::{explore, explore_cloned, explore_replayed, Bounds, ExploreError, PANICKED};

#[test]
fn a_merge_compared_by_behaviour_is_audited_against_the_record() {
    let toy = Toy {
        compared: Compared::ByBehaviour,
        ..Toy::new(30)
    };
    for found in [explore(&toy), explore_cloned(&toy), explore_replayed(&toy)] {
        let report = found.unwrap();
        // The first audit finds that the worlds cannot be compared whole,
        // on fresh worlds; every later one passes against the record.
        assert!(report.audits() > 1, "{report}");
        assert_eq!(report.recorded(), report.audits() - 1, "{report}");
    }
}

#[test]
fn worlds_compared_whole_are_not_audited_against_the_record() {
    let report = explore(&Toy::new(30)).unwrap();
    assert!(report.audits() > 1, "{report}");
    assert_eq!(report.recorded(), 0, "{report}");
}

/// Two ways to node 3, then two steps that ask nothing, then a decision.
static CHAIN: [Node; 8] = [
    Node::Ask(&[1, 2]),
    Node::Then(3),
    Node::Then(3),
    Node::Then(4),
    Node::Then(5),
    Node::Ask(&[6, 7]),
    Node::End,
    Node::End,
];

#[test]
fn a_quiet_point_no_state_is_visited_from_is_not_audited_by_behaviour() {
    // The second list reaches the nodes 3, 4 and 5 after the first.
    let whole = explore(&Graph::new(&CHAIN)).unwrap();
    assert_eq!((whole.audits(), whole.recorded()), (3, 0), "{whole}");
    // By behaviour: the merge at 3 is audited on fresh worlds, which finds
    // how worlds are compared. The step from 4 asks nothing, so no state
    // is visited from it and nothing merges there. The step from 5 asks a
    // decision, and the list is followed on against the record.
    let graph = Graph {
        by_behaviour: true,
        ..Graph::new(&CHAIN)
    };
    for found in [
        explore(&graph),
        explore_cloned(&graph),
        explore_replayed(&graph),
    ] {
        let report = found.unwrap();
        assert_eq!((report.audits(), report.recorded()), (2, 1), "{report}");
        assert_eq!(report.states(), whole.states(), "{report}");
    }
}

#[test]
fn a_list_with_fewer_steps_left_than_the_record_is_audited_on_fresh_worlds() {
    // [0] reaches node 3 in two steps and [1] in three. Within four steps
    // the first run ends; the second, followed on from node 3, is cut off
    // at node 4, where the record has a state that asks a decision.
    static NODES: [Node; 7] = [
        Node::Ask(&[1, 2]),
        Node::Then(3),
        Node::Then(6),
        Node::Ask(&[4, 4]),
        Node::Ask(&[5, 5]),
        Node::End,
        Node::Then(3),
    ];
    let graph = Graph {
        by_behaviour: true,
        bounds: Bounds::new().depth(4),
        ..Graph::new(&NODES)
    };
    let report = explore(&graph).unwrap();
    // The merge at the end, node 5, finds how worlds are compared; the
    // merge at node 4 follows the record to that end; the merge at node 3
    // is the one the record does not settle.
    assert_eq!((report.audits(), report.recorded()), (3, 1), "{report}");
}

#[test]
fn a_list_whose_followed_step_panics_is_audited_on_fresh_worlds() {
    // Node 0 comes back to itself through node 1, which finds how worlds
    // are compared; node 2 comes back to itself through node 3, and its
    // other answer panics. The walk audits the merge at node 2 before it
    // tries that answer: the first audit run follows one quiet point and
    // passes, a seeded run answers 1 and panics, and both lists, followed
    // on fresh worlds, panic alike.
    static NODES: [Node; 5] = [
        Node::Ask(&[1, 2]),
        Node::Then(0),
        Node::Ask(&[3, 4]),
        Node::Then(2),
        Node::Panics,
    ];
    let graph = Graph {
        by_behaviour: true,
        bounds: Bounds::new().repeats_allowed().audit(8, 1),
        ..Graph::new(&NODES)
    };
    let found = explore(&graph);
    let Err(ExploreError::Broken { property, answers }) = found else {
        panic!("{found:?}");
    };
    assert_eq!((property, answers), (PANICKED, vec![1, 1]));
}

#[test]
fn a_field_left_out_of_the_digest_does_not_follow_the_record() {
    // The lists that merge at the count 30 have both ended, which finds
    // how worlds are compared. The next merge is of two lists whose hidden
    // parities differ: the second, followed on, reaches a state the record
    // does not have, and both are followed on fresh worlds.
    let toy = Toy {
        hidden: true,
        compared: Compared::ByBehaviour,
        ..Toy::new(30)
    };
    for found in [explore(&toy), explore_cloned(&toy), explore_replayed(&toy)] {
        assert!(
            matches!(
                found,
                Err(ExploreError::Diverged {
                    seed: None,
                    at: 0,
                    ..
                })
            ),
            "{found:?}"
        );
    }
}

/// Node 6 digests as node 4, which it is not: from both, answer 0 goes to
/// node 7, but answer 1 goes to node 7 from node 4 and to node 8 from
/// node 6. Node 3 is reached twice first, which finds how worlds are
/// compared.
static WRONG_AT_ONE: [Node; 9] = [
    Node::Ask(&[1, 2, 6]),
    Node::Then(3),
    Node::Then(3),
    Node::Ask(&[4, 5]),
    Node::Ask(&[7, 7]),
    Node::End,
    Node::Ask(&[7, 8]),
    Node::End,
    Node::End,
];

#[test]
fn a_digest_only_a_seeded_audit_run_tells_apart_is_found_with_its_seed() {
    // The first audit run answers 0, where nodes 4 and 6 agree; the run
    // seeded with 1 answers 1 first, where they do not.
    let graph = Graph {
        by_behaviour: true,
        alias: &[(6, 4)],
        bounds: Bounds::new().audit(2, 4),
        ..Graph::new(&WRONG_AT_ONE)
    };
    for found in [
        explore(&graph),
        explore_cloned(&graph),
        explore_replayed(&graph),
    ] {
        let Err(ExploreError::Diverged {
            first,
            second,
            seed,
            at,
            ..
        }) = found
        else {
            panic!("{found:?}");
        };
        assert_eq!((first, second, seed, at), (vec![0, 0], vec![2], Some(1), 0));
    }
}

/// As [`WRONG_AT_ONE`], with three answers, and nodes 4 and 6 disagreeing
/// on answer 0 only.
static WRONG_AT_ZERO: [Node; 9] = [
    Node::Ask(&[1, 2, 6]),
    Node::Then(3),
    Node::Then(3),
    Node::Ask(&[4, 5]),
    Node::Ask(&[7, 7, 7]),
    Node::End,
    Node::Ask(&[8, 7, 7]),
    Node::End,
    Node::End,
];

#[test]
fn the_first_audit_run_answers_zero_past_the_list() {
    // One audit run, unseeded, answers 0 and finds the wrong digest. A run
    // seeded with 0 answers 2 first, where nodes 4 and 6 agree.
    let graph = Graph {
        by_behaviour: true,
        alias: &[(6, 4)],
        bounds: Bounds::new().audit(1, 4),
        ..Graph::new(&WRONG_AT_ZERO)
    };
    for found in [
        explore(&graph),
        explore_cloned(&graph),
        explore_replayed(&graph),
    ] {
        let Err(ExploreError::Diverged {
            first,
            second,
            seed,
            at,
            ..
        }) = found
        else {
            panic!("{found:?}");
        };
        assert_eq!((first, second, seed, at), (vec![0, 0], vec![2], None, 0));
    }
}

#[test]
fn a_list_cut_off_at_the_depth_bound_where_the_record_ends_is_not_settled_by_it() {
    // Node 10 digests as node 4 and node 11 as node 6, which they are not:
    // [0, 0] reaches node 4 in three steps, and its answer ends the run at
    // node 6; [2] reaches node 10 in four, and its answer goes on to node
    // 11, which digests as that end. Followed on, [2] is cut off there at
    // the bound on depth, which is not the end the record holds, so both
    // lists are followed on fresh worlds, where they part.
    static NODES: [Node; 13] = [
        Node::Ask(&[1, 2, 5]),
        Node::Then(3),
        Node::Then(3),
        Node::Ask(&[4, 9]),
        Node::Ask(&[6, 6]),
        Node::Then(7),
        Node::End,
        Node::Then(8),
        Node::Then(10),
        Node::End,
        Node::Ask(&[11, 11]),
        Node::Then(12),
        Node::End,
    ];
    let graph = Graph {
        by_behaviour: true,
        alias: &[(10, 4), (11, 6)],
        bounds: Bounds::new().depth(5),
        ..Graph::new(&NODES)
    };
    for found in [
        explore(&graph),
        explore_cloned(&graph),
        explore_replayed(&graph),
    ] {
        let Err(ExploreError::Diverged {
            first,
            second,
            seed,
            at,
            ..
        }) = found
        else {
            panic!("{found:?}");
        };
        assert_eq!((first, second, seed, at), (vec![0, 0], vec![2], None, 1));
    }
}

/// [0, 0] reaches node 4, and its answer goes on to node 6 and ends at
/// node 7. [2] reaches node 4 through node 8.
static BACK_THROUGH: [Node; 10] = [
    Node::Ask(&[1, 2, 5]),
    Node::Then(3),
    Node::Then(3),
    Node::Ask(&[4, 9]),
    Node::Ask(&[6, 6]),
    Node::Then(8),
    Node::Then(7),
    Node::End,
    Node::Then(4),
    Node::End,
];

#[test]
fn a_list_followed_back_to_a_quiet_point_it_passed_is_not_settled_by_the_record() {
    // Node 8 digests as node 6. Followed on from node 4, [2] comes to
    // node 6, whose digest it passed at node 8: its run stops there as a
    // cycle, which is not the end the record holds, so both lists are
    // followed on fresh worlds. With a sound digest, the record settles it.
    let sound = Graph {
        by_behaviour: true,
        ..Graph::new(&BACK_THROUGH)
    };
    let aliased = Graph {
        alias: &[(8, 6)],
        ..sound
    };
    for (graph, recorded) in [(sound, 2), (aliased, 1)] {
        for found in [
            explore(&graph),
            explore_cloned(&graph),
            explore_replayed(&graph),
        ] {
            let report = found.unwrap();
            assert_eq!(
                (report.audits(), report.recorded()),
                (3, recorded),
                "{report}"
            );
        }
    }
}
