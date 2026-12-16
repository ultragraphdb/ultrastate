// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 06:55:00 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_multi/spec/ParliamentLegislator.tla
// Inputs:     sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2
// Commit:     65ff988fd01a, uncommitted changes (for information)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
// Obligations: checked, budget 700000000
// Command:    gen --multiple_out_files --obligation_budget=700000000 --check_crate --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out
// Content:    sha256 697cfb16413fb0b7b80f13c6d6c26b9a3b86cbec7d513a087dfcbef8c2be89cc

//! The type `MessageSeq3`.

use crate::{Message, MessageCase};

/// `MessageSeq3` (ParliamentLegislator.tla:79).
/// At most 3 values of `Message`. Every slot from `len` on holds `FILL`, so the
/// derived equality, order and hash see the items alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageSeq3 {
    /// `Len(q)`.
    len: u8,
    /// The items, then `FILL`.
    items: [Message; 3],
}

impl MessageSeq3 {
    /// The value of every slot from `len` on, which no getter returns.
    const FILL: Message = Message(MessageCase::NextBallot { to: 0, b: 0, n: 0 });

    /// `<<>>`.
    pub(crate) const EMPTY: Self = Self {
        len: 0,
        items: [Self::FILL; 3],
    };

    /// The sequence of `items`; `None` when they number more than 3.
    #[must_use]
    pub fn try_from_items(items: impl IntoIterator<Item = Message>) -> Option<Self> {
        let mut q = Self {
            len: 0,
            items: [Self::FILL; 3],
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

    /// `Append(q, x)`. The obligations prove `Len(q) < 3`, so the fallback, `q`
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
