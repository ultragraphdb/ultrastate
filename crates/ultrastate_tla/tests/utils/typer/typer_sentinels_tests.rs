// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{IntDomain, Sentinel, TlaType};

use crate::typing_model::{type_of, unsupported};

#[test]
fn an_integer_sentinel_stands_outside_its_domain() {
    let sentinel = Sentinel::new("NoB", -1);
    assert_eq!(
        type_of("OptB"),
        TlaType::Int(IntDomain::new(
            Some("OptB"),
            vec![-1, 0, 1, 2],
            Some(sentinel)
        ))
    );
}

#[test]
fn a_sentinel_inside_its_domain_is_refused() {
    assert_eq!(
        unsupported("OptZ"),
        "OptZ, whose sentinel Zero lies inside its domain"
    );
}

#[test]
fn a_nested_sentinel_is_evaluated_in_its_frame() {
    let TlaType::Int(domain) = type_of("LetSentinel") else {
        panic!("LetSentinel")
    };
    assert_eq!(domain.sentinel(), Some(&Sentinel::new("None", -1)));
}

#[test]
fn a_sentinel_record_stands_outside_its_record_set() {
    let slot = type_of("Slot");
    let TlaType::Record(record) = &slot else {
        panic!("Slot")
    };
    assert_eq!(record.sentinel(), Some("NoVote"));
    assert_eq!(slot.cardinality(), Some(3));
}

#[test]
fn a_sentinel_record_inside_its_record_set_is_refused() {
    assert_eq!(
        unsupported("Inside"),
        "Inside, whose sentinel NoV lies inside its record set"
    );
}

#[test]
fn a_set_is_not_a_sentinel_record() {
    assert_eq!(
        unsupported("SetSentinel"),
        "SetSentinel, whose sentinel B is not a record"
    );
}
