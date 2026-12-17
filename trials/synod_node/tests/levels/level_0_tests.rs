// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Level 0: the core alone, without a program or a disk.

use crate::utils_tests::{Arrivals, ClusterRun, CoreCount, CoreScenario};
use longshore_explore::{check, Bounds};
use paxos_single::{step, Node, PRIEST};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use synod_node::StoredNode;

/// The most nodes a count goes through before it gives up.
const MOST: usize = 1_000_000;

#[test]
fn a_count_stops_at_its_bound() {
    let arrivals = Arrivals::in_cluster(0, ClusterRun::shared());
    assert!(CoreCount::of(0, &arrivals, 10).is_err());
}

/// The states and the pairs of state and event, the restart left out, for each node.
const COUNTS: [(usize, usize); 3] = [(761, 29_542), (1_375, 53_677), (25, 876)];

#[test]
fn the_core_alone_is_counted() {
    let cluster = ClusterRun::shared();
    for (me, expected) in PRIEST.into_iter().zip(COUNTS) {
        let start = Instant::now();
        let count = CoreCount::of(me, &Arrivals::in_cluster(me, cluster), MOST).unwrap();
        println!("node {me}: {count}; {:.2?}", start.elapsed());
        assert_eq!((count.nodes().len(), count.pairs()), expected);
    }
}

#[test]
fn the_pairs_of_the_cluster_are_those_of_its_receipt() {
    let cluster = ClusterRun::shared();
    assert_eq!(cluster.states(), 3_085_868);
    let mut pairs = 0;
    for me in PRIEST {
        let count = CoreCount::of(me, &Arrivals::in_cluster(me, cluster), MOST).unwrap();
        assert_eq!(count.nodes(), &nodes_of(me, cluster));
        // The receipt counts the restart too, which may happen to every node.
        pairs += count.pairs() + count.nodes().len();
    }
    assert_eq!(pairs, 86_256);
}

/// What waits for a store in the Synod is at most a decree. The program can also hold back the message
/// of a step that stores, as other protocols need; this protocol does not show it.
#[test]
fn no_step_of_the_synod_both_stores_and_sends() {
    let cluster = ClusterRun::shared();
    for me in PRIEST {
        let arrivals = Arrivals::in_cluster(me, cluster);
        for node in nodes_of(me, cluster) {
            for event in arrivals.at(&node) {
                let after = step(node, *event);
                let stores = StoredNode::of(&after.node()) != StoredNode::of(&node);
                assert!(!stores || after.out().is_none(), "{node:?} {event:?}");
            }
        }
    }
}

fn nodes_of(me: i32, cluster: &ClusterRun) -> HashSet<Node> {
    let nodes = cluster.nodes().iter();
    nodes.filter(|n| n.me() == me).copied().collect()
}

#[test]
fn longshores_explorer_finds_the_same_nodes() {
    let cluster = ClusterRun::shared();
    let bounds = Bounds::new()
        .faults(0)
        .repeats_allowed()
        .steps(1_000_000)
        .states(usize::MAX)
        .timeout(Duration::from_secs(60));
    for me in PRIEST {
        let arrivals = Arrivals::in_cluster(me, cluster);
        let count = CoreCount::of(me, &arrivals, MOST).unwrap();
        for in_arena in [true, false] {
            let report = check(&CoreScenario::new(me, arrivals.clone(), in_arena, bounds)).unwrap();
            println!(
                "node {me}, copied {in_arena}: {} states, {} generated, {:.2?}",
                report.states, report.generated, report.elapsed
            );
            assert_eq!(report.states, count.nodes().len());
        }
    }
}
