// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:34 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_reads/spec/RaftReads.tla
// Inputs:     sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8
// Commit:     none, uncommitted changes (for information)
// Model:      N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_reads examples/raft/raft_reads/spec examples/raft/raft_reads/spec/config/MCRaftReadsCluster.cfg examples/raft/raft_reads/out
// Content:    sha256 c60c947cd17c2069d5dd2ae001f110dae4b0c91058ea6bf51719b25f0bba1a18

//! The type `MessageSeq2`.

use crate::{Message, MessageCase};

/// `MessageSeq2` (RaftReads.tla:48).
/// At most 2 values of `Message`. Every slot from `len` on holds `FILL`, so the
/// derived equality, order and hash see the items alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageSeq2 {
    /// `Len(q)`.
    len: u8,
    /// The items, then `FILL`.
    items: [Message; 2],
}

impl MessageSeq2 {
    /// The value of every slot from `len` on, which no getter returns.
    const FILL: Message = Message(MessageCase::Check {
        to: 0,
        from: 0,
        term: 0,
        read: 0,
    });

    /// `<<>>`.
    pub(crate) const EMPTY: Self = Self {
        len: 0,
        items: [Self::FILL; 2],
    };

    /// The sequence of `items`; `None` when they number more than 2.
    #[must_use]
    pub fn try_from_items(items: impl IntoIterator<Item = Message>) -> Option<Self> {
        let mut q = Self {
            len: 0,
            items: [Self::FILL; 2],
        };
        for x in items {
            let slot = q.items.get_mut(usize::from(q.len))?;
            *slot = x;
            q.len += 1;
        }
        Some(q)
    }

    /// `Len(q)`.
    #[must_use]
    pub fn len(&self) -> i32 {
        i32::from(self.len)
    }

    /// `q = <<>>`.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// `q[i + 1]`: the item at position `i` from 0; `None` from `Len(q)` on.
    #[must_use]
    pub fn get(&self, i: usize) -> Option<Message> {
        self.iter().nth(i)
    }

    /// The items, first to last.
    pub fn iter(&self) -> impl Iterator<Item = Message> + '_ {
        self.items.iter().take(usize::from(self.len)).copied()
    }

    /// `Append(q, x)`. The obligations prove `Len(q) < 2`, so the fallback, `q`
    /// unchanged, is never taken.
    pub(crate) fn push(self, x: Message) -> Self {
        let mut q = self;
        let slot = q.items.get_mut(usize::from(q.len));
        debug_assert!(slot.is_some(), "a sequence within its capacity (T3)");
        if let Some(slot) = slot {
            *slot = x;
            q.len += 1;
        }
        q
    }

    /// `[i \in 1..len |-> f(i)]`: each item appended through `push`.
    pub(crate) fn from_fn(len: i32, f: impl Fn(i32) -> Message) -> Self {
        (1..=len).fold(Self::EMPTY, |q, i| q.push(f(i)))
    }
}
