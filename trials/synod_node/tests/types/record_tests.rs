// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Record` and `Identity`.

use paxos_single::PRIEST;
use synod_node::{Identity, Record, RecordError, StoredNode, RECORD};

const GROUP: u64 = 7;

fn record(identity: &Identity, fields: [i32; 5]) -> [u8; RECORD] {
    // What the bytes were before must not matter.
    let mut bytes = [0xEE; RECORD];
    Record::write(&mut bytes, identity, &StoredNode::from_fields(fields));
    bytes
}

/// Every record of the specification's values.
fn all_fields() -> impl Iterator<Item = [i32; 5]> {
    (0..3_i32.pow(5)).map(|n| [1, 3, 9, 27, 81].map(|digit| n / digit % 3 - 1))
}

#[test]
fn every_record_comes_back() {
    for me in PRIEST {
        let identity = Identity::new(GROUP, me).unwrap();
        for fields in all_fields() {
            let read = Record::read(&record(&identity, fields), &identity);
            assert_eq!(read, Ok(StoredNode::from_fields(fields)));
        }
    }
}

#[test]
fn a_record_of_another_group_or_node_is_refused() {
    let bytes = record(&Identity::new(GROUP, 1).unwrap(), [0; 5]);
    let read = |group, me| Record::read(&bytes, &Identity::new(group, me).unwrap());
    assert_eq!(read(GROUP + 1, 1), Err(RecordError::Group));
    assert_eq!(read(GROUP, 2), Err(RecordError::Node));
}

#[test]
fn values_outside_the_specification_are_refused() {
    let identity = Identity::new(GROUP, 1).unwrap();
    for field in 0..5 {
        for value in [2, -2, i32::MAX, i32::MIN] {
            let mut fields = [0; 5];
            fields[field] = value;
            let read = Record::read(&record(&identity, fields), &identity);
            assert_eq!(read, Err(RecordError::Value), "field {field}: {value}");
        }
    }
}

#[test]
fn only_nodes_of_the_specification_have_an_identity() {
    for me in PRIEST {
        let identity = Identity::new(GROUP, me).unwrap();
        assert_eq!((identity.group(), identity.me()), (GROUP, me));
    }
    assert_eq!(Identity::new(GROUP, -1), None);
    assert_eq!(Identity::new(GROUP, 3), None);
}
