// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `StoredNode`.

use crate::utils_tests::ClusterRun;
use paxos_single::{step, Event};
use synod_node::StoredNode;

#[test]
fn a_restored_node_is_what_a_crash_leaves_of_it() {
    let cluster = ClusterRun::shared();
    assert!(!cluster.nodes().is_empty());
    for node in cluster.nodes() {
        let restored = StoredNode::of(node).node(node.me()).unwrap();
        let left = step(*node, Event::forget()).node();
        assert_eq!(restored, left);
        assert_eq!(step(restored, Event::forget()).node(), left);
    }
}

#[test]
fn values_outside_the_specification_give_no_node() {
    assert!(StoredNode::from_fields([0; 5]).node(0).is_some());
    for field in 0..5 {
        let mut fields = [0; 5];
        fields[field] = -2;
        assert_eq!(StoredNode::from_fields(fields).node(0), None);
    }
}
