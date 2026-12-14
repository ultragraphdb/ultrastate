// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_codegen::{GenError, IntRange, RustType};

fn int(lo: i64, hi: i64) -> RustType {
    RustType::Int(IntRange::new(lo, hi))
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
    let some = RustType::Opt(Box::new(RustType::Union("Message".to_owned())));
    assert_eq!(none.merge(&some).unwrap(), some);
}

#[test]
fn merge_gives_an_empty_set_the_other_domain() {
    let empty = RustType::Bits(String::new());
    let priests = RustType::Bits("PRIEST".to_owned());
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
        (RustType::Struct("Node".to_owned()), "Node"),
        (RustType::Union("Event".to_owned()), "Event"),
        (RustType::Bits("PRIEST".to_owned()), "Set"),
        (RustType::Array(3, Box::new(int(0, 1))), "[Int; 3]"),
        (
            RustType::Opt(Box::new(RustType::Union("Message".to_owned()))),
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
    assert_eq!(RustType::Struct("Holder".to_owned()).seq_name(), None);
    assert_eq!(RustType::Opt(Box::new(int(0, 1))).seq_name(), None);
}
