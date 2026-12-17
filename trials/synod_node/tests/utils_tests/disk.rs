// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a node's disk holds.

use synod_node::{Identity, Record, StoredNode};

/// The contents of a node's two files; `None` if there is no such file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Disk {
    pub record: Option<Vec<u8>>,
    pub new: Option<Vec<u8>>,
}

impl Disk {
    /// The stored fields in the record, if it is whole and this node's.
    pub fn stored(&self, identity: &Identity) -> Option<StoredNode> {
        let bytes = self.record.as_deref()?.try_into().ok()?;
        Record::read(bytes, identity).ok()
    }
}
