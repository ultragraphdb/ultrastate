// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{GenError, IntRange, RustType, SetDomain, TypeKind, TypeTable};
use ultrastate_tla::IntSet;

use crate::utils_tests::synod_model;

fn table() -> TypeTable {
    TypeTable::read(synod_model()).unwrap()
}

#[test]
fn reads_the_node_types_in_dependency_order() {
    let t = table();
    let names: Vec<&str> = t.defs().iter().map(|d| d.name()).collect();
    assert_eq!(
        names,
        [
            "Status",
            "VoteSlot",
            "Node",
            "LocalEvent",
            "Message",
            "Event"
        ]
    );
}

#[test]
fn reads_domains_and_the_integers_met() {
    let t = table();
    let domains: Vec<(&str, &IntSet)> = t.domains().iter().map(|(n, v)| (n.as_str(), v)).collect();
    assert_eq!(domains, [("PRIEST", &IntSet::interval(0, 2))]);
    assert_eq!(t.int_range(), IntRange::new(-1, 2));
    assert_eq!(
        t.field_values("LastVote", "vbal"),
        Some(&IntSet::interval(-1, 1))
    );
    assert_eq!(t.field_values("LastVote", "nothing"), None);
}

#[test]
fn maps_each_field_to_a_rust_type() {
    let t = table();
    let node = t.struct_fields("Node").unwrap();
    let field = |name: &str| node.iter().find(|f| f.name() == name).unwrap().ty().clone();
    assert_eq!(field("me"), RustType::Int(IntRange::new(0, 2)));
    assert_eq!(field("status"), RustType::Enum("Status".to_owned()));
    assert_eq!(
        field("quorum"),
        RustType::Bits(SetDomain::of(0..=2).unwrap())
    );
    assert_eq!(
        field("prevVotes"),
        RustType::Array(3, Box::new(RustType::record("VoteSlot")))
    );
    assert_eq!(node.len(), 11);
    assert_eq!(node[0].location().line(), 38);
}

#[test]
fn unions_carry_their_variants() {
    let t = table();
    let tags: Vec<&str> = t
        .union_variants("Message")
        .unwrap()
        .iter()
        .map(|v| v.tag())
        .collect();
    assert_eq!(
        tags,
        ["NextBallot", "LastVote", "BeginBallot", "Voted", "Success"]
    );
    assert_eq!(t.union_variants("Event").unwrap().len(), 14);
    let status = t.defs().iter().find(|d| d.name() == "Status").unwrap();
    assert_eq!(
        status.kind(),
        &TypeKind::Enum(vec![
            "idle".to_owned(),
            "trying".to_owned(),
            "polling".to_owned()
        ])
    );
}

#[test]
fn refuses_a_name_that_is_not_its_kind() {
    let t = table();
    assert!(matches!(
        t.union_variants("Node"),
        Err(GenError::Internal(_))
    ));
    assert!(matches!(
        t.struct_fields("Message"),
        Err(GenError::Internal(_))
    ));
}

#[test]
fn prints_fields_private_or_crate_visible() {
    let t = table();
    let private = t.type_items("").unwrap();
    let node = private.iter().find(|i| i.name() == "Node").unwrap();
    assert!(node.def().contains("\n    me: Int,\n"), "{}", node.def());
    let visible = t.type_items("pub(crate) ").unwrap();
    let shared = visible.iter().find(|i| i.name() == "Node").unwrap();
    assert!(
        shared.def().contains("\n    pub(crate) me: Int,\n"),
        "{}",
        shared.def()
    );
    let event = visible.iter().find(|i| i.name() == "Event").unwrap();
    assert!(
        event
            .def()
            .contains("pub struct Event(pub(crate) EventCase);"),
        "{}",
        event.def()
    );
    let lone = private.iter().find(|i| i.name() == "Event").unwrap();
    assert!(
        lone.def().contains("pub struct Event(EventCase);"),
        "{}",
        lone.def()
    );
    let suffixes: Vec<&str> = event.impls().iter().map(|(s, _)| s.as_str()).collect();
    assert_eq!(suffixes, ["case", "debug", "from"]);
    let (_, from) = &event.impls()[2];
    assert!(from.contains("impl From<LocalEvent> for Event {"), "{from}");
    assert!(from.contains("impl From<Message> for Event {"), "{from}");
}

#[test]
fn indexes_a_union_and_refuses_others() {
    let t = table();
    let index = t.index_impl("Message").unwrap();
    assert!(index.contains("pub const COUNT: usize = 204;"));
    assert!(t.index_impl("Node").is_err());
}
