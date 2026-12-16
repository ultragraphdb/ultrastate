// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use ultrastate_codegen::{GenError, IntRange, RustType, SetDomain};

fn int(lo: i64, hi: i64) -> RustType {
    RustType::Int(IntRange::new(lo, hi))
}

/// A set whose elements take `values`.
fn bits(values: &[i64]) -> RustType {
    RustType::Bits(SetDomain::of(values.iter().copied()).unwrap())
}

/// The fields `name` of type `ty`, as a record or a union carries those wider than declared.
fn wider(name: &str, ty: RustType) -> BTreeMap<String, RustType> {
    BTreeMap::from([(name.to_owned(), ty)])
}

#[test]
fn merge_joins_integer_ranges() {
    assert_eq!(int(0, 1).merge(&int(-1, 0)).unwrap(), int(-1, 1));
}

#[test]
fn merge_takes_the_known_side() {
    assert_eq!(
        RustType::Unknown.merge(&RustType::Bool).unwrap(),
        RustType::Bool
    );
    assert_eq!(
        RustType::Bool.merge(&RustType::Unknown).unwrap(),
        RustType::Bool
    );
    let none = RustType::Opt(Box::new(RustType::Unknown));
    let some = RustType::Opt(Box::new(RustType::union("Message")));
    assert_eq!(none.merge(&some).unwrap(), some);
}

#[test]
fn merge_gives_an_empty_set_the_other_domain() {
    let empty = RustType::Bits(SetDomain::EMPTY);
    let priests = bits(&[0, 1, 2]);
    assert_eq!(empty.merge(&priests).unwrap(), priests);
    assert_eq!(priests.merge(&empty).unwrap(), priests);
}

#[test]
fn merge_joins_the_elements_of_arrays_of_one_length_and_of_one_sequence_struct() {
    let array = |lo, hi| RustType::Array(2, Box::new(int(lo, hi)));
    assert_eq!(array(0, 1).merge(&array(0, 3)).unwrap(), array(0, 3));
    let longer = RustType::Array(3, Box::new(int(0, 1)));
    assert!(array(0, 1).merge(&longer).is_err());
    let seq = |name: &str, n, hi| RustType::Seq(name.to_owned(), n, Box::new(int(0, hi)));
    assert_eq!(
        seq("IntSeq2", 2, 1).merge(&seq("IntSeq2", 2, 3)).unwrap(),
        seq("IntSeq2", 2, 3)
    );
    assert!(seq("IntSeq2", 2, 1).merge(&seq("IntSeq3", 2, 1)).is_err());
    assert!(seq("IntSeq2", 2, 1).merge(&seq("IntSeq2", 3, 1)).is_err());
}

#[test]
fn merge_refuses_different_types() {
    let error = RustType::Bool.merge(&int(0, 1)).unwrap_err();
    assert!(matches!(error, GenError::Unsupported { .. }), "{error}");
    let same = RustType::Enum("Status".to_owned());
    assert_eq!(same.merge(&same).unwrap(), same);
}

#[test]
fn integers_compute_in_i32_and_store_as_int() {
    let x = int(-1, 2);
    assert!(x.is_int());
    assert_eq!(x.range(), Some(IntRange::new(-1, 2)));
    assert_eq!(RustType::Bool.range(), None);
    assert_eq!(x.compute_type().unwrap(), "i32");
    assert_eq!(x.storage_type().unwrap(), "Int");
    assert_eq!(x.store("(a + b)"), "narrow(a + b)");
    assert_eq!(x.load("s.bal"), "i32::from(s.bal)");
    assert_eq!(RustType::Bool.store("t"), "t");
    assert_eq!(RustType::Bool.load("t"), "t");
}

#[test]
fn prints_each_type() {
    let cases = [
        (RustType::Bool, "bool"),
        (RustType::Enum("Status".to_owned()), "Status"),
        (RustType::record("Node"), "Node"),
        (RustType::union("Event"), "Event"),
        (bits(&[0, 1, 2]), "Set"),
        (RustType::subset("PairSet"), "PairSet"),
        (RustType::Array(3, Box::new(int(0, 1))), "[Int; 3]"),
        (
            RustType::Opt(Box::new(RustType::union("Message"))),
            "Option<Message>",
        ),
    ];
    for (ty, text) in cases {
        assert_eq!(ty.compute_type().unwrap(), text);
    }
    assert!(matches!(
        RustType::Unknown.compute_type(),
        Err(GenError::Internal(_))
    ));
    assert!(matches!(
        RustType::Unknown.storage_type(),
        Err(GenError::Internal(_))
    ));
}

#[test]
fn only_a_sequence_has_a_struct_name() {
    let seq = RustType::Seq("IntSeq2".to_owned(), 2, Box::new(int(0, 1)));
    assert_eq!(seq.seq_name(), Some("IntSeq2"));
    assert_eq!(RustType::record("Holder").seq_name(), None);
    assert_eq!(RustType::Opt(Box::new(int(0, 1))).seq_name(), None);
}

#[test]
fn merge_joins_the_domains_of_two_sets() {
    let joined = bits(&[0, 2]).merge(&bits(&[2, 7])).unwrap();
    assert_eq!(joined, bits(&[0, 2, 7]));
}

#[test]
fn merge_keeps_each_field_either_record_holds_wider() {
    let node = |fields| RustType::Struct("Node".to_owned(), fields);
    let both = |a: &RustType, b: &RustType| (a.merge(b).unwrap(), b.merge(a).unwrap());
    let acc = node(wider("acc", bits(&[0, 6])));
    assert_eq!(
        both(&acc, &RustType::record("Node")),
        (acc.clone(), acc.clone())
    );
    let other = node(wider("acc", bits(&[1])));
    let joined = node(wider("acc", bits(&[0, 1, 6])));
    assert_eq!(both(&acc, &other), (joined.clone(), joined));
    let n = node(wider("n", int(0, 9)));
    let (there, back) = both(&acc, &n);
    assert_eq!(there, back);
    let mut fields = wider("acc", bits(&[0, 6]));
    let _none = fields.insert("n".to_owned(), int(0, 9));
    assert_eq!(there, node(fields));
    assert!(acc.merge(&RustType::record("Other")).is_err());
    let message = RustType::Union("Message".to_owned(), wider("Ping.v", int(0, 9)));
    assert_eq!(message.merge(&RustType::union("Message")).unwrap(), message);
}

#[test]
fn merge_of_bitset_structs_may_lack_what_either_may() {
    let loose = RustType::Subset("PairSet".to_owned(), true);
    let whole = RustType::subset("PairSet");
    assert_eq!(loose.merge(&whole).unwrap(), loose);
    assert_eq!(whole.merge(&loose).unwrap(), loose);
    assert_eq!(whole.merge(&whole).unwrap(), whole);
    assert!(whole.merge(&RustType::subset("MessageSet")).is_err());
}

#[test]
fn a_value_that_holds_a_set_that_may_lack_an_element_may_lack_it() {
    let loose = RustType::Subset("PairSet".to_owned(), true);
    let holders = |item: &RustType| {
        [
            item.clone(),
            RustType::Array(2, Box::new(item.clone())),
            RustType::Opt(Box::new(item.clone())),
            RustType::Seq("PairSetSeq2".to_owned(), 2, Box::new(item.clone())),
            RustType::Struct("Node".to_owned(), wider("h", item.clone())),
            RustType::Union("Message".to_owned(), wider("Ping.h", item.clone())),
        ]
    };
    for ty in holders(&loose) {
        assert!(ty.may_lack(), "{ty:?}");
        assert!(!ty.declared().may_lack(), "{ty:?}");
    }
    for ty in holders(&RustType::subset("PairSet")) {
        assert!(!ty.may_lack(), "{ty:?}");
    }
    assert!(!bits(&[0]).may_lack());
}

#[test]
fn the_declared_type_drops_what_the_obligations_prove() {
    let node = RustType::Struct("Node".to_owned(), wider("acc", bits(&[9])));
    let message = RustType::Union("Message".to_owned(), wider("Ping.v", int(0, 9)));
    assert_eq!(node.declared(), RustType::record("Node"));
    assert_eq!(message.declared(), RustType::union("Message"));
    assert_eq!(bits(&[3]).declared(), bits(&[3]));
    assert_eq!(int(0, 9).declared(), int(0, 9));
}
