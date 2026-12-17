// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The type `StoredNode`.

use paxos_single::{init_node, Node};

/// The fields of a node that must survive a crash, together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StoredNode {
    fields: [i32; StoredNode::FIELDS],
}

impl StoredNode {
    /// The number of fields.
    pub const FIELDS: usize = 5;

    /// The fields of `node` to store.
    #[must_use]
    pub fn of(node: &Node) -> Self {
        Self {
            fields: [
                node.outcome(),
                node.last_tried(),
                node.prev_bal(),
                node.prev_dec(),
                node.next_bal(),
            ],
        }
    }

    /// These values, in the order `outcome`, `last_tried`, `prev_bal`, `prev_dec`, `next_bal`.
    #[must_use]
    pub const fn from_fields(fields: [i32; Self::FIELDS]) -> Self {
        Self { fields }
    }

    /// The values, in the same order.
    #[must_use]
    pub const fn fields(&self) -> &[i32; Self::FIELDS] {
        &self.fields
    }

    /// Node `me` with these fields, and the others as they are at the beginning; `None` if a value
    /// lies outside the specification.
    #[must_use]
    pub fn node(&self, me: i32) -> Option<Node> {
        let blank = init_node(me);
        let [outcome, last_tried, prev_bal, prev_dec, next_bal] = self.fields;
        Node::try_new(
            me,
            outcome,
            last_tried,
            prev_bal,
            prev_dec,
            next_bal,
            blank.status(),
            blank.prev_votes(),
            blank.quorum(),
            blank.voters(),
            blank.decree(),
        )
    }
}
