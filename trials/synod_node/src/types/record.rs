// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Record`.

use crate::utils::{checksum, covered, get, put};
use crate::{Identity, Place, RecordError, StoredNode};

/// The bytes of one copy of a record: what direct I/O reads and writes at once.
pub const BLOCK: usize = 4096;

const GROUP: usize = 8;
const NODE: usize = 16;
const PLACE: usize = 20;

/// Each stored field begins a sector of its own, behind the first. A block that is torn then mixes
/// old fields with new ones, as it would in a record too large for one sector.
const SECTOR: usize = 512;

/// The layout of a node's record in a block: a checksum over all that follows, the number of the
/// group, the node, the place the block is for, and the stored fields. Numbers are little-endian,
/// and all other bytes are 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Record;

impl Record {
    /// Fills `block` with the record of `stored` for `place`.
    pub fn write(block: &mut [u8; BLOCK], identity: &Identity, place: Place, stored: &StoredNode) {
        block.fill(0);
        put(block, GROUP, &identity.group().to_le_bytes());
        put(block, NODE, &identity.me().to_le_bytes());
        put(block, PLACE, &place_number(place).to_le_bytes());
        for (at, field) in (SECTOR..).step_by(SECTOR).zip(stored.fields()) {
            put(block, at, &field.to_le_bytes());
        }
        let sum = checksum(covered(block));
        put(block, 0, &sum.to_le_bytes());
    }

    /// The stored fields in `block`, if it is a whole copy that was written for `place`.
    ///
    /// # Errors
    /// [`RecordError`] says why it is not.
    pub fn read(
        block: &[u8; BLOCK],
        identity: &Identity,
        place: Place,
    ) -> Result<StoredNode, RecordError> {
        if u64::from_le_bytes(get(block, 0)) != checksum(covered(block)) {
            return Err(RecordError::Checksum);
        }
        if u64::from_le_bytes(get(block, GROUP)) != identity.group() {
            return Err(RecordError::Group);
        }
        if i32::from_le_bytes(get(block, NODE)) != identity.me() {
            return Err(RecordError::Node);
        }
        if u32::from_le_bytes(get(block, PLACE)) != place_number(place) {
            return Err(RecordError::Place);
        }
        let field = |i: usize| i32::from_le_bytes(get(block, SECTOR * (i + 1)));
        let stored = StoredNode::from_fields([field(0), field(1), field(2), field(3), field(4)]);
        match stored.node(identity.me()) {
            Some(_) => Ok(stored),
            None => Err(RecordError::Value),
        }
    }
}

/// Not 0, so that a block never written does not name a place.
const fn place_number(place: Place) -> u32 {
    match place {
        Place::First => 1,
        Place::Second => 2,
    }
}
