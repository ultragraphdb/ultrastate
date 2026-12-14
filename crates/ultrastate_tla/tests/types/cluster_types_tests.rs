// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{ClusterTypes, TlaType};

use crate::utils_tests::synod_model;

#[test]
fn the_cluster_variables_have_finite_types() {
    let types = ClusterTypes::read(synod_model()).unwrap();
    let names: Vec<&str> = types
        .variables()
        .iter()
        .map(|variable| variable.name())
        .collect();
    assert_eq!(names, ["nodes", "net", "votes"]);
    let TlaType::Subset(net) = types.variable("net").unwrap().ty() else {
        panic!("net")
    };
    assert!(matches!(net.as_ref(), TlaType::Union(message) if message.name() == Some("Message")));
    assert_eq!(net.cardinality(), Some(204));
    let TlaType::Function(nodes) = types.variable("nodes").unwrap().ty() else {
        panic!("nodes")
    };
    assert!(matches!(nodes.range(), TlaType::Record(node) if node.name() == Some("Node")));
    let TlaType::Function(votes) = types.variable("votes").unwrap().ty() else {
        panic!("votes")
    };
    let TlaType::Subset(pairs) = votes.range() else {
        panic!("votes' range")
    };
    assert_eq!(pairs.cardinality(), Some(4));
    assert!(types.variable("nothing").is_none());
}

#[test]
fn each_variable_is_typed_at_its_conjunct_of_type_ok() {
    let types = ClusterTypes::read(synod_model()).unwrap();
    let lines: Vec<(&str, String, usize)> = types
        .variables()
        .iter()
        .map(|v| {
            (
                v.name(),
                v.typed_at().module().to_owned(),
                v.typed_at().line(),
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            ("nodes", "SynodCluster".to_owned(), 22),
            ("net", "SynodCluster".to_owned(), 23),
            ("votes", "SynodCluster".to_owned(), 24),
        ]
    );
}
