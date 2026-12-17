// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 09:43:50 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_core/spec/RaftServer.tla
// Inputs:     sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10
// Commit:     04b8e772c7e5 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/raft_core/spec examples/raft/raft_core/spec/config/MCRaftCluster.cfg examples/raft/raft_core/out
// Content:    sha256 f8a89f8f2254725120b871f5217ca906f82b1e8da599e2015df72269cf78f14f

//! The type `MessageSeq2`.

use crate::{Message, MessageCase};

/// `MessageSeq2` (RaftServer.tla:64).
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
    const FILL: Message = Message(MessageCase::RequestVote {
        to: 0,
        term: 0,
        candidate_id: 0,
        last_log_index: 0,
        last_log_term: 0,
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

    /// `q[i]`. The obligations prove `i` in `1..=Len(q)`, so the fallback is never taken.
    pub(crate) fn item(self, i: i32) -> Message {
        let found = usize::try_from(i)
            .ok()
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| self.get(i));
        debug_assert!(found.is_some(), "an index in 1..=Len(q) (T3)");
        found.unwrap_or(Self::FILL)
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
