// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:28:19 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_sessions/spec/RaftSessions.tla
// Inputs:     sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_sessions examples/raft/raft_sessions/spec examples/raft/raft_sessions/spec/config/MCRaftSessionsCluster.cfg examples/raft/raft_sessions/out
// Content:    sha256 326a4c899332a6fc507c553861e12fba508b2dd099fe96415c9a4d4b6cf7ce8c

//! The type `CommandSeq2`.

use crate::Command;

/// `CommandSeq2` (RaftSessionsCluster.tla:31).
/// At most 2 values of `Command`. Every slot from `len` on holds `FILL`, so the
/// derived equality, order and hash see the items alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CommandSeq2 {
    /// `Len(q)`.
    len: u8,
    /// The items, then `FILL`.
    items: [Command; 2],
}

impl CommandSeq2 {
    /// The value of every slot from `len` on, which no getter returns.
    const FILL: Command = Command {
        client: 0,
        serial: 0,
    };

    /// `<<>>`.
    pub(crate) const EMPTY: Self = Self {
        len: 0,
        items: [Self::FILL; 2],
    };

    /// The sequence of `items`; `None` when they number more than 2.
    #[must_use]
    pub fn try_from_items(items: impl IntoIterator<Item = Command>) -> Option<Self> {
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
    pub fn get(&self, i: usize) -> Option<Command> {
        self.iter().nth(i)
    }

    /// The items, first to last.
    pub fn iter(&self) -> impl Iterator<Item = Command> + '_ {
        self.items.iter().take(usize::from(self.len)).copied()
    }

    /// `q[i]`. The obligations prove `i` in `1..=Len(q)`, so the fallback is never taken.
    pub(crate) fn item(self, i: i32) -> Command {
        let found = usize::try_from(i)
            .ok()
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| self.get(i));
        debug_assert!(found.is_some(), "an index in 1..=Len(q) (T3)");
        found.unwrap_or(Self::FILL)
    }

    /// `Append(q, x)`. The obligations prove `Len(q) < 2`, so the fallback, `q`
    /// unchanged, is never taken.
    pub(crate) fn push(self, x: Command) -> Self {
        let mut q = self;
        let slot = q.items.get_mut(usize::from(q.len));
        debug_assert!(slot.is_some(), "a sequence within its capacity (T3)");
        if let Some(slot) = slot {
            *slot = x;
            q.len += 1;
        }
        q
    }
}
