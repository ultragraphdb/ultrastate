// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `Record`.

use crate::utils::{get, put};
use crate::{Identity, RecordError, StoredNode};

/// The bytes of a record.
pub const RECORD: usize = 32;

const NODE: usize = 8;
const FIELDS: usize = 12;

/// The layout of a node's record: the number of the group, the node, and the stored fields. Numbers
/// are little-endian.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Record;

impl Record {
    /// Fills `bytes` with the record of `stored`.
    pub fn write(bytes: &mut [u8; RECORD], identity: &Identity, stored: &StoredNode) {
        put(bytes, 0, &identity.group().to_le_bytes());
        put(bytes, NODE, &identity.me().to_le_bytes());
        for (at, field) in (FIELDS..).step_by(4).zip(stored.fields()) {
            put(bytes, at, &field.to_le_bytes());
        }
    }

    /// The stored fields in `bytes`, if they are a record of this node.
    ///
    /// # Errors
    /// [`RecordError`] says why they are not.
    pub fn read(bytes: &[u8; RECORD], identity: &Identity) -> Result<StoredNode, RecordError> {
        if u64::from_le_bytes(get(bytes, 0)) != identity.group() {
            return Err(RecordError::Group);
        }
        if i32::from_le_bytes(get(bytes, NODE)) != identity.me() {
            return Err(RecordError::Node);
        }
        let field = |i: usize| i32::from_le_bytes(get(bytes, FIELDS + 4 * i));
        let stored = StoredNode::from_fields([field(0), field(1), field(2), field(3), field(4)]);
        match stored.node(identity.me()) {
            Some(_) => Ok(stored),
            None => Err(RecordError::Value),
        }
    }
}
