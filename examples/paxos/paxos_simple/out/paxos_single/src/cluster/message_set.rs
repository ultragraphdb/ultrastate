// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
//
// Generated:  2026-12-14 03:53:48 UTC
// Generator:  ultrastate_codegen 0.1.0 (gen)
// Parser:     tla-rs f1f6c668965d
// Source:     examples/paxos/paxos_simple/spec/SynodPriest.tla (ultrastate 445c69e9248a, committed)
// Model:      N = 3, MaxBallot = 1, MaxDecree = 1, Buggy = FALSE
// Obligations: checked
// Command:    gen --multiple_out_files --check_crate --folder_out_name=paxos_single examples/paxos/paxos_simple/spec examples/paxos/paxos_simple/spec/MCSynodCluster.cfg examples/paxos/paxos_simple/out
// Content:    sha256 07c7c3ba57fa5cc405f64cfeb7d0659843d4d05d153f3134be05bb2b7b36ba10

//! The type `MessageSet`.

use crate::Message;

/// The subsets of `Message` (SynodCluster.tla:17), as a bitset: bit `i` holds the element numbered
/// `i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MessageSet {
    /// The bits, `64` to a word.
    words: [u64; 4],
}

impl MessageSet {
    /// `{}`.
    pub const EMPTY: Self = Self { words: [0; 4] };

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
