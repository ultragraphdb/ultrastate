// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{
    EnumType, Field, FunctionType, IntDomain, Location, RecordType, SeqType, TlaType, UnionType,
    Variant,
};

fn int(values: &[i64]) -> TlaType {
    TlaType::Int(IntDomain::new(None, values.to_vec(), None))
}

fn field(name: &str, ty: TlaType) -> Field {
    Field::new(name, ty, Location::new("M", 1, 1))
}

#[test]
fn cardinalities_multiply_and_add() {
    assert_eq!(TlaType::Bool(vec![false, true]).cardinality(), Some(2));
    assert_eq!(int(&[3, 1, 2, 1]).cardinality(), Some(3));
    let strings = TlaType::Enum(EnumType::new(None, vec!["a".to_owned(), "b".to_owned()]));
    assert_eq!(strings.cardinality(), Some(2));
    assert_eq!(
        TlaType::Subset(Box::new(int(&[0, 1, 2]))).cardinality(),
        Some(8)
    );
    let function = TlaType::Function(FunctionType::new(int(&[0, 1]), int(&[0, 1, 2])));
    assert_eq!(function.cardinality(), Some(9));
    assert_eq!(
        TlaType::Tuple(vec![int(&[0, 1]), int(&[0, 1, 2])]).cardinality(),
        Some(6)
    );
    let record = RecordType::new(None, vec![field("a", int(&[0, 1]))], Some("None"));
    assert_eq!(TlaType::Record(record).cardinality(), Some(3));
    let variants = vec![
        Variant::new("A", vec![], Location::new("M", 1, 1)),
        Variant::new(
            "B",
            vec![field("x", int(&[0, 1, 2]))],
            Location::new("M", 2, 1),
        ),
    ];
    assert_eq!(
        TlaType::Union(UnionType::new(None, variants)).cardinality(),
        Some(4)
    );
}

#[test]
fn a_cardinality_beyond_u128_is_none() {
    let wide = TlaType::Subset(Box::new(int(&(0..200).collect::<Vec<_>>())));
    assert_eq!(wide.cardinality(), None);
    let deep = TlaType::Function(FunctionType::new(
        int(&(0..200).collect::<Vec<_>>()),
        int(&[0, 1, 2]),
    ));
    assert_eq!(deep.cardinality(), None);
}

#[test]
fn a_sequence_type_counts_the_sequences_of_every_length_up_to_its_capacity() {
    let seq = |element: TlaType, capacity| TlaType::Seq(SeqType::new(element, capacity));
    // 1 + 3 + 9 + 27.
    assert_eq!(seq(int(&[0, 1, 2]), 3).cardinality(), Some(40));
    assert_eq!(seq(int(&[0, 1, 2]), 0).cardinality(), Some(1));
    assert_eq!(seq(int(&[]), 4).cardinality(), Some(1));
    assert_eq!(seq(int(&[7]), 4).cardinality(), Some(5));
    let lengths = u128::try_from(usize::MAX).unwrap() + 1;
    assert_eq!(seq(int(&[7]), usize::MAX).cardinality(), Some(lengths));
    // 1 + 2^127 fits; adding 2^128 does not.
    assert_eq!(seq(int(&[0, 1]), 127).cardinality(), Some(u128::MAX));
    assert_eq!(seq(int(&[0, 1]), 128).cardinality(), None);
    let wide = TlaType::Subset(Box::new(int(&(0..200).collect::<Vec<_>>())));
    assert_eq!(seq(wide, 1).cardinality(), None);
}

#[test]
fn a_sequence_type_keeps_its_element_type_and_capacity() {
    let seq = SeqType::new(int(&[0, 1]), 3);
    assert_eq!((seq.element(), seq.capacity()), (&int(&[0, 1]), 3));
}
