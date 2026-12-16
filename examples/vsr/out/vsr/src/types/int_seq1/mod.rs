// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 04:29:10 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/vsr/spec/VsrReplica.tla
// Inputs:     sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088
// Commit:     7a3eb5e88711, uncommitted changes (for information)
// Model:      N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec examples/vsr/spec/MCVsrCluster.cfg examples/vsr/out
// Content:    sha256 16b2e41065aa01ef55b9c3f4e60aa2b08b2b19196b9fade9cce34af7f58201d0

//! The type `IntSeq1`.

use crate::{narrow, Int};

/// `IntSeq1` (VsrReplica.tla:53).
/// At most 1 values of `i32`. Every slot from `len` on holds `FILL`, so the
/// derived equality, order and hash see the items alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IntSeq1 {
    /// `Len(q)`.
    len: u8,
    /// The items, then `FILL`.
    items: [Int; 1],
}

impl IntSeq1 {
    /// The value of every slot from `len` on, which no getter returns.
    const FILL: Int = 0;

    /// `<<>>`.
    pub(crate) const EMPTY: Self = Self {
        len: 0,
        items: [Self::FILL; 1],
    };

    /// The sequence of `items`; `None` when they number more than 1 or one lies outside its set.
    #[must_use]
    pub fn try_from_items(items: impl IntoIterator<Item = i32>) -> Option<Self> {
        let mut q = Self {
            len: 0,
            items: [Self::FILL; 1],
        };
        for x in items {
            let valid = (0..=1).contains(&x);
            if !valid {
                return None;
            }
            let slot = q.items.get_mut(usize::from(q.len))?;
            *slot = narrow(x);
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
    pub fn get(&self, i: usize) -> Option<i32> {
        self.iter().nth(i)
    }

    /// The items, first to last.
    pub fn iter(&self) -> impl Iterator<Item = i32> + '_ {
        self.items
            .iter()
            .take(usize::from(self.len))
            .map(|x| i32::from(*x))
    }

    /// `q[i]`. The obligations prove `i` in `1..=Len(q)`, so the fallback is never taken.
    pub(crate) fn item(self, i: i32) -> i32 {
        let found = usize::try_from(i)
            .ok()
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| self.get(i));
        debug_assert!(found.is_some(), "an index in 1..=Len(q) (T3)");
        found.unwrap_or(i32::from(Self::FILL))
    }

    /// `Append(q, x)`. The obligations prove `Len(q) < 1`, so the fallback, `q`
    /// unchanged, is never taken.
    pub(crate) fn push(self, x: i32) -> Self {
        let mut q = self;
        let slot = q.items.get_mut(usize::from(q.len));
        debug_assert!(slot.is_some(), "a sequence within its capacity (T3)");
        if let Some(slot) = slot {
            *slot = narrow(x);
            q.len += 1;
        }
        q
    }
}
