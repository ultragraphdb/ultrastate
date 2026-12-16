// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-16 05:47:30 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/raft/spec/RaftServer.tla
// Inputs:     sha256 7a4bc257716eec3bf1da0e03e67465dc31589a402b74ebbb5426e540c65f7740
// Commit:     6eb8b1d88552 (for information)
// Model:      N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
// Obligations: checked, budget 200000000
// Command:    gen --multiple_out_files --check_crate --folder_out_name=raft examples/raft/spec examples/raft/spec/MCRaftCluster.cfg examples/raft/out
// Content:    sha256 e479c1bf1983b2848cf9c865f6df4c65f4f979c60af701e275bb44616d484a3a

//! The type `MessageSet`.

use crate::Message;

/// The subsets of `Message`, as a bitset: bit `i` holds the element numbered `i`. `TypeOK` types
/// `net` with them (RaftCluster.tla:39).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageSet {
    /// The bits, `64` to a word.
    words: [u64; 20],
}

impl MessageSet {
    /// `{}`.
    pub const EMPTY: Self = Self { words: [0; 20] };

    /// The set of `elements`; `None` when one lies outside `Message`.
    #[must_use]
    pub fn try_from_elements(elements: impl IntoIterator<Item = Message>) -> Option<Self> {
        let mut words = [0; 20];
        for x in elements {
            let i = x.index()?;
            let word = words.get_mut(i / 64)?;
            let one: u64 = 1;
            *word |= one << (i % 64);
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
                    return Some(w * 64 + b);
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
            .get(i / 64)
            .is_some_and(|w| (*w >> (i % 64)) & 1 == 1)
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
            if let Some(word) = words.get_mut(i / 64) {
                let one: u64 = 1;
                *word |= one << (i % 64);
            }
        }
        Self { words }
    }
}
