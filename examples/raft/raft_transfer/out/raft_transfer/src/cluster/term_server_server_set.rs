// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-17 08:17:35 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/raft_transfer/spec/RaftTransfer.tla
// Inputs:     sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3
// Commit:     none, uncommitted changes (for information)
// Model:      N = 2, MaxTerm = 2, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft_transfer examples/raft/raft_transfer/spec examples/raft/raft_transfer/spec/config/MCRaftTransferCluster.cfg examples/raft/raft_transfer/out
// Content:    sha256 ebd61cac6299be725194e5fadd9ae96c557d30b5cd6ad65d51418ee597ab5ffc

//! The type `TermServerServerSet`.

/// The subsets of `0..2 \X 0..1 \X 0..1`, as a bitset: bit `i` holds the element numbered `i`.
/// `TypeOK` types `begun` with them (RaftTransferCluster.tla:28).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TermServerServerSet {
    /// The bits, `16` to a word.
    words: [u16; 1],
}

impl TermServerServerSet {
    /// `{}`.
    pub const EMPTY: Self = Self { words: [0; 1] };

    /// The set of `elements`; `None` when one lies outside `0..2 \X 0..1 \X 0..1`.
    #[must_use]
    pub fn try_from_elements(elements: impl IntoIterator<Item = (i32, i32, i32)>) -> Option<Self> {
        let mut words = [0; 1];
        for x in elements {
            let i = Self::index_of(x)?;
            let word = words.get_mut(i / 16)?;
            let one: u16 = 1;
            *word |= one << (i % 16);
        }
        Some(Self { words })
    }

    /// `x \in self`.
    #[must_use]
    pub fn contains(self, x: (i32, i32, i32)) -> bool {
        Self::index_of(x).is_some_and(|i| self.has(i))
    }

    /// The elements, in the order they are numbered.
    pub fn iter(self) -> impl Iterator<Item = (i32, i32, i32)> {
        let mut words = self.words;
        let mut w = 0;
        core::iter::from_fn(move || {
            while let Some(word) = words.get_mut(w) {
                if *word != 0 {
                    let b = usize::try_from(word.trailing_zeros()).unwrap_or(0);
                    *word &= *word - 1;
                    return Some(w * 16 + b);
                }
                w += 1;
            }
            None
        })
        .filter_map(|i| {
            let x = Self::element_at(i);
            debug_assert!(x.is_some(), "a position numbers an element");
            x
        })
    }

    /// `Cardinality(self)`.
    #[must_use]
    pub fn len(self) -> usize {
        self.words
            .iter()
            .map(|w| usize::try_from(w.count_ones()).unwrap_or(0))
            .sum()
    }

    /// `self = {}`.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self == Self::EMPTY
    }

    /// Whether bit `i` is set.
    fn has(self, i: usize) -> bool {
        self.words
            .get(i / 16)
            .is_some_and(|w| (*w >> (i % 16)) & 1 == 1)
    }

    /// `self \cup {x}`. The generated code adds only elements of the set's domain: the
    /// obligations prove it of every message sent, and the type invariant, which the model
    /// checks, of every element of a history variable. The fallback, which leaves the set as
    /// it is, is never taken.
    pub(crate) fn with(self, x: (i32, i32, i32)) -> Self {
        let i = Self::index_of(x);
        debug_assert!(i.is_some(), "an element of the set's domain");
        let mut words = self.words;
        if let Some(i) = i {
            if let Some(word) = words.get_mut(i / 16) {
                let one: u16 = 1;
                *word |= one << (i % 16);
            }
        }
        Self { words }
    }

    /// The number of `x` among the tuples; `None` outside them.
    fn index_of(x: (i32, i32, i32)) -> Option<usize> {
        let (x0, x1, x2) = x;
        if (0..=2).contains(&x0) && (0..=1).contains(&x1) && (0..=1).contains(&x2) {
            usize::try_from(x0 * 4 + x1 * 2 + x2).ok()
        } else {
            None
        }
    }

    /// The tuple numbered `i`, the inverse of `index_of`; `None` from 12 on.
    fn element_at(i: usize) -> Option<(i32, i32, i32)> {
        if i >= 12 {
            return None;
        }
        Some((
            i32::try_from(i / 4 % 3).unwrap_or(0),
            i32::try_from(i / 2 % 2).unwrap_or(0),
            i32::try_from(i % 2).unwrap_or(0),
        ))
    }
}
