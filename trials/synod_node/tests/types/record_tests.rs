// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Tests of `Record`, `Identity` and `Place`.

use crate::utils_tests::seal;
use paxos_single::PRIEST;
use synod_node::{Identity, Place, Record, RecordError, StoredNode, BLOCK};

const GROUP: u64 = 7;
const SECTOR: usize = 512;

fn block(identity: &Identity, place: Place, fields: [i32; 5]) -> [u8; BLOCK] {
    // What lay in the block before must not matter.
    let mut block = [0xEE; BLOCK];
    Record::write(
        &mut block,
        identity,
        place,
        &StoredNode::from_fields(fields),
    );
    block
}

/// Every record of the specification's values.
fn all_fields() -> impl Iterator<Item = [i32; 5]> {
    (0..3_i32.pow(5)).map(|n| [1, 3, 9, 27, 81].map(|digit| n / digit % 3 - 1))
}

#[test]
fn every_record_comes_back_from_its_place() {
    for me in PRIEST {
        let identity = Identity::new(GROUP, me).unwrap();
        for place in [Place::First, Place::Second] {
            for fields in all_fields() {
                let read = Record::read(&block(&identity, place, fields), &identity, place);
                assert_eq!(read, Ok(StoredNode::from_fields(fields)));
            }
        }
    }
}

#[test]
fn a_record_of_another_group_node_or_place_is_refused() {
    let identity = Identity::new(GROUP, 1).unwrap();
    let record = block(&identity, Place::First, [0; 5]);
    let other_group = Identity::new(GROUP + 1, 1).unwrap();
    let other_node = Identity::new(GROUP, 2).unwrap();
    let read = |who: &Identity, place| Record::read(&record, who, place);
    assert_eq!(read(&other_group, Place::First), Err(RecordError::Group));
    assert_eq!(read(&other_node, Place::First), Err(RecordError::Node));
    assert_eq!(read(&identity, Place::Second), Err(RecordError::Place));
}

#[test]
fn no_altered_bit_passes() {
    let identity = Identity::new(GROUP, 1).unwrap();
    let whole = block(&identity, Place::First, [1, 0, -1, 1, 0]);
    for bit in 0..BLOCK * 8 {
        let mut altered = whole;
        altered[bit / 8] ^= 1 << (bit % 8);
        let read = Record::read(&altered, &identity, Place::First);
        assert_eq!(read, Err(RecordError::Checksum), "bit {bit}");
    }
}

#[test]
fn no_mixture_of_two_records_passes() {
    let identity = Identity::new(GROUP, 1).unwrap();
    let old = block(&identity, Place::First, [-1; 5]);
    let new = block(&identity, Place::First, [1; 5]);
    let empty = [0; BLOCK];
    let mut mixtures = 0;
    for before in [old, empty] {
        for kept in 0_u32..1 << (BLOCK / SECTOR) {
            let mut torn = before;
            for sector in (0..BLOCK / SECTOR).filter(|s| kept >> s & 1 == 1) {
                let range = sector * SECTOR..(sector + 1) * SECTOR;
                torn[range.clone()].copy_from_slice(&new[range]);
            }
            let read = Record::read(&torn, &identity, Place::First);
            if torn != before && torn != new {
                assert!(read.is_err(), "sectors {kept:#b}");
                mixtures += 1;
            }
        }
    }
    // Six of the eight sectors differ, and neither none nor all of the six is a mixture.
    assert_eq!(mixtures, 2 * 4 * (64 - 2));
}

#[test]
fn a_block_never_written_is_refused_even_if_its_checksum_fits() {
    let identity = Identity::new(0, 0).unwrap();
    let mut empty = [0; BLOCK];
    assert_eq!(
        Record::read(&empty, &identity, Place::First),
        Err(RecordError::Checksum)
    );
    seal(&mut empty);
    assert_eq!(
        Record::read(&empty, &identity, Place::First),
        Err(RecordError::Place)
    );
}

#[test]
fn values_outside_the_specification_are_refused() {
    let identity = Identity::new(GROUP, 1).unwrap();
    for field in 0..5 {
        let mut fields = [0; 5];
        fields[field] = 2;
        let record = block(&identity, Place::Second, fields);
        let read = Record::read(&record, &identity, Place::Second);
        assert_eq!(read, Err(RecordError::Value), "field {field}");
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

#[test]
fn the_two_places_do_not_overlap() {
    assert_eq!(Place::First.other(), Place::Second);
    assert_eq!(Place::Second.other(), Place::First);
    assert_eq!(
        Place::First.offset().abs_diff(Place::Second.offset()),
        BLOCK
    );
}
