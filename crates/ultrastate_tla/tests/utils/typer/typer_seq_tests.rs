// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `BSeq(S, n)`: the sequences over `S` of length at most `n`.

use ultrastate_tla::{IntDomain, Refusal, SeqType, TlaType};

use crate::typing_model::{refusal, type_of};

fn seq(ty: &TlaType) -> &SeqType {
    let TlaType::Seq(seq) = ty else {
        panic!("{ty:?} is not a sequence type")
    };
    seq
}

#[test]
fn a_bseq_is_its_element_type_and_capacity() {
    let queue = type_of("Queue");
    let b = TlaType::Int(IntDomain::new(Some("B"), vec![0, 1, 2], None));
    assert_eq!(queue, TlaType::Seq(SeqType::new(b, 2)));
    assert_eq!(seq(&queue).capacity(), 2);
    // 1 + 3 + 9 sequences.
    assert_eq!(queue.cardinality(), Some(13));
}

#[test]
fn sequences_nest_in_records_and_functions_with_a_constant_capacity() {
    let TlaType::Record(nested) = type_of("Nested") else {
        panic!("Nested is not a record type")
    };
    let TlaType::Function(f) = nested.field("f").unwrap().ty() else {
        panic!("f is not a function type")
    };
    assert_eq!(seq(f.range()).element(), &TlaType::Bool(vec![false, true]));
    let q = seq(nested.field("q").unwrap().ty());
    // Max = 2 in the model's configuration.
    assert_eq!(q.capacity(), 2);
    assert!(matches!(q.element(), TlaType::Record(slot) if slot.name() == Some("Slot")));
    // f: (1 + 2)^2 functions; q: 1 + 3 + 9 sequences of the three slots.
    assert_eq!(TlaType::Record(nested).cardinality(), Some(9 * 13));
}

#[test]
fn a_sequence_of_tagged_records_keeps_its_union() {
    let outbox = type_of("Outbox");
    assert!(matches!(seq(&outbox).element(), TlaType::Union(u) if u.name() == Some("Msgs")));
    assert_eq!(outbox.cardinality(), Some(1 + 3));
}

#[test]
fn cardinalities_count_every_length_and_overflow_to_none() {
    assert_eq!(type_of("Empty").cardinality(), Some(1));
    assert_eq!(type_of("Units").cardinality(), Some(6));
    // 100^40 exceeds u128.
    assert_eq!(type_of("Wide").cardinality(), None);
}

#[test]
fn a_capacity_that_is_negative_or_not_a_constant_is_refused_as_written() {
    let capacity = |written: &str, line| (Refusal::SeqCapacity(written.to_owned()), Some(line));
    assert_eq!(refusal("Negative"), capacity("0 - 1", 54));
    assert_eq!(refusal("LetCap"), capacity("k", 55));
}

#[test]
fn sequences_over_an_unbounded_set_or_without_a_capacity_are_refused() {
    let unbounded = |domain: &str, line| (Refusal::UnboundedDomain(domain.to_owned()), Some(line));
    assert_eq!(refusal("SeqNat"), unbounded("Nat", 56));
    assert_eq!(refusal("AllSeqs"), unbounded("Seq", 57));
}
