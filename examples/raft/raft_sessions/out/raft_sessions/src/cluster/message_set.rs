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
// Content:    sha256 f14ea80aaec0b58e35d9001183f4d66a085eff90de22047df83472667f27a3a8

//! The type `MessageSet`.

use crate::Message;

/// The subsets of `Message`, as a bitset: bit `i` holds the element numbered `i`. `TypeOK` types
/// `net` with them (RaftSessionsCluster.tla:30).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageSet {
    /// The bits, `32` to a word.
    words: [u32; 1],
}

impl MessageSet {
    /// `{}`.
    pub const EMPTY: Self = Self { words: [0; 1] };

    /// The set of `elements`; `None` when one lies outside `Message`.
    #[must_use]
    pub fn try_from_elements(elements: impl IntoIterator<Item = Message>) -> Option<Self> {
        let mut words = [0; 1];
        for x in elements {
            let i = x.index()?;
            let word = words.get_mut(i / 32)?;
            let one: u32 = 1;
            *word |= one << (i % 32);
        }
        Some(Self { words })
    }

    /// `x \in self`.
    #[must_use]
    pub fn contains(self, x: Message) -> bool {
        x.index().is_some_and(|i| self.has(i))
    }

    /// The elements, in the order they are numbered.
    pub fn iter(self) -> impl Iterator<Item = Message> {
        let mut words = self.words;
        let mut w = 0;
        core::iter::from_fn(move || {
            while let Some(word) = words.get_mut(w) {
                if *word != 0 {
                    let b = usize::try_from(word.trailing_zeros()).unwrap_or(0);
                    *word &= *word - 1;
                    return Some(w * 32 + b);
                }
                w += 1;
            }
            None
        })
        .filter_map(|i| {
            let x = Message::from_index(i);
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
            .get(i / 32)
            .is_some_and(|w| (*w >> (i % 32)) & 1 == 1)
    }

    /// `self \cup {x}`. The generated code adds only elements of the set's domain: the
    /// obligations prove it of every message sent, and the type invariant, which the model
    /// checks, of every element of a history variable. The fallback, which leaves the set as
    /// it is, is never taken.
    pub(crate) fn with(self, x: Message) -> Self {
        let i = x.index();
        debug_assert!(i.is_some(), "an element of the set's domain");
        let mut words = self.words;
        if let Some(i) = i {
            if let Some(word) = words.get_mut(i / 32) {
                let one: u32 = 1;
                *word |= one << (i % 32);
            }
        }
        Self { words }
    }
}
