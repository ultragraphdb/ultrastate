// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntSet, NodeTypes, TlaType};

use crate::utils_tests::process::{fixture_model, in_own_process};
use crate::utils_tests::synod_model;

fn synod() -> NodeTypes {
    NodeTypes::read(synod_model()).unwrap()
}

#[test]
fn node_has_the_priest_fields_in_order() {
    let types = synod();
    let names: Vec<&str> = types
        .node()
        .fields()
        .iter()
        .map(|field| field.name())
        .collect();
    let expected = [
        "me",
        "outcome",
        "lastTried",
        "prevBal",
        "prevDec",
        "nextBal",
        "status",
        "prevVotes",
        "quorum",
        "voters",
        "decree",
    ];
    assert_eq!(names, expected);
    assert_eq!(types.node().name(), Some("Node"));
}

#[test]
fn node_admits_as_many_values_as_its_fields_multiply_to() {
    // 3^8 for me, the five optional ballots and decrees, status and decree; 10^3 vote slots
    // (NoVote and 3 * 3 votes, per priest); 2^3 for each of quorum and voters.
    let node = TlaType::Record(synod().node().clone());
    assert_eq!(node.cardinality(), Some(6_561 * 1_000 * 64));
}

#[test]
fn domains_carry_their_bounds_and_sentinels() {
    let types = synod();
    let priest = types.domain("Priest").unwrap();
    assert_eq!(
        (priest.values(), priest.sentinel()),
        (&IntSet::interval(0, 2), None)
    );
    let ballot = types.domain("OptBallot").unwrap();
    assert_eq!((ballot.lower(), ballot.upper()), (Some(-1), Some(1)));
    let sentinel = ballot.sentinel().unwrap();
    assert_eq!((sentinel.name(), sentinel.value()), ("NoBallot", -1));
    assert_eq!(
        types
            .domain("OptDecree")
            .unwrap()
            .sentinel()
            .unwrap()
            .name(),
        "NoDecree"
    );
    assert!(types.domain("Nothing").is_none());
}

#[test]
fn status_is_an_enumeration_in_the_specification_order() {
    let types = synod();
    let TlaType::Enum(status) = types.node().field("status").unwrap().ty() else {
        panic!("status")
    };
    assert_eq!(status.name(), Some("Status"));
    assert_eq!(status.values(), ["idle", "trying", "polling"]);
}

#[test]
fn a_vote_slot_is_a_record_with_a_sentinel_record() {
    let types = synod();
    let TlaType::Function(votes) = types.node().field("prevVotes").unwrap().ty() else {
        panic!("prevVotes")
    };
    let TlaType::Record(slot) = votes.range() else {
        panic!("VoteSlot")
    };
    assert_eq!(
        (slot.name(), slot.sentinel()),
        (Some("VoteSlot"), Some("NoVote"))
    );
    assert_eq!(slot.field("got").unwrap().ty(), &TlaType::Bool(vec![true]));
    assert_eq!(votes.range().cardinality(), Some(10));
    assert!(matches!(votes.domain(), TlaType::Int(priest) if priest.name() == Some("Priest")));
}

#[test]
fn events_are_the_local_events_and_the_messages() {
    let types = synod();
    assert_eq!(types.event().variants().len(), 14);
    assert_eq!(
        TlaType::Union(types.event().clone()).cardinality(),
        Some(235)
    );
    assert_eq!(
        TlaType::Union(types.message().clone()).cardinality(),
        Some(204)
    );
    let start = types.event().variant("StartPolling").unwrap();
    let fields: Vec<&str> = start.fields().iter().map(|field| field.name()).collect();
    assert_eq!(fields, ["q", "d"]);
    assert!(types.event().variant("Nothing").is_none());
}

#[test]
fn a_field_names_where_it_is_declared() {
    let types = synod();
    let me = types.node().field("me").unwrap();
    assert_eq!(me.location().module(), "SynodPriest");
    assert!(me.location().line() > 0 && me.location().column() > 0);
    assert_eq!(
        types.event().variant("Voted").unwrap().location().module(),
        "SynodPriest"
    );
}

#[test]
fn without_node_out_the_outbox_holds_one_message() {
    let types = synod();
    assert!(types.step_result().is_none());
    assert_eq!(types.capacity(), 1);
}

/// The capacity of the outbox of `ty`, a `[node : Node, out : BSeq(Message, n)]`.
fn outbox_capacity(ty: &TlaType) -> Option<usize> {
    let TlaType::Record(record) = ty else {
        return None;
    };
    match record.field("out").map(ultrastate_tla::Field::ty) {
        Some(TlaType::Seq(out)) => Some(out.capacity()),
        _ => None,
    }
}

#[test]
fn node_out_is_typed_as_the_specification_writes_it_whatever_replaces_it() {
    let _peak_mb = in_own_process(
        module_path!(),
        "node_out_is_typed_as_the_specification_writes_it_whatever_replaces_it",
        || {
            // The configuration replaces NodeOut, an outbox of three messages, by one of four.
            let model = fixture_model("OutboxReplaced");
            let types = NodeTypes::read(&model).unwrap();
            assert_eq!(types.capacity(), 3);
            let written = TlaType::Record(types.step_result().unwrap().clone());
            assert_eq!(outbox_capacity(&written), Some(3));
            // The configuration's NodeOut is what `tla-rs` checks, and what `type_of` reads.
            assert_eq!(outbox_capacity(&model.type_of("NodeOut").unwrap()), Some(4));
            assert!(model.overrides("NodeOut"));
            assert!(!model.overrides("Node"));
            assert!(!model.overrides("NoSuchDefinition"));
        },
    );
}
