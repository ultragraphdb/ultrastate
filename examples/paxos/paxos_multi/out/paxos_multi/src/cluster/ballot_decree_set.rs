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
// Content:    sha256 b50068176d13ba4b7e6da1f42ff74ae12a1f82c080efd08ec5408fc4c4fbdfc6

//! The type `BallotDecreeSet`.

/// The subsets of `0..1 \X 0..1`, as a bitset: bit `i` holds the element numbered `i`. `TypeOK`
/// types `votes` with them (ParliamentCluster.tla:34).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BallotDecreeSet {
    /// The bits, `8` to a word.
    words: [u8; 1],
}

impl BallotDecreeSet {
    /// `{}`.
    pub const EMPTY: Self = Self { words: [0; 1] };

    /// The set of `elements`; `None` when one lies outside `0..1 \X 0..1`.
    #[must_use]
    pub fn try_from_elements(elements: impl IntoIterator<Item = (i32, i32)>) -> Option<Self> {
        let mut words = [0; 1];
        for x in elements {
            let i = Self::index_of(x)?;
            let word = words.get_mut(i / 8)?;
            let one: u8 = 1;
            *word |= one << (i % 8);
        }
        Some(Self { words })
    }

    /// `x \in self`.
    #[must_use]
    pub fn contains(self, x: (i32, i32)) -> bool {
        Self::index_of(x).is_some_and(|i| self.has(i))
    }

    /// The elements, in the order they are numbered.
    pub fn iter(self) -> impl Iterator<Item = (i32, i32)> {
        let mut words = self.words;
        let mut w = 0;
        core::iter::from_fn(move || {
            while let Some(word) = words.get_mut(w) {
                if *word != 0 {
                    let b = usize::try_from(word.trailing_zeros()).unwrap_or(0);
                    *word &= *word - 1;
                    return Some(w * 8 + b);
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
            .get(i / 8)
            .is_some_and(|w| (*w >> (i % 8)) & 1 == 1)
    }

    /// `self \cup {x}`. The generated code adds only elements of the set's domain: the
    /// obligations prove it of every message sent, and the type invariant, which the model
    /// checks, of every element of a history variable. The fallback, which leaves the set as
    /// it is, is never taken.
    pub(crate) fn with(self, x: (i32, i32)) -> Self {
        let i = Self::index_of(x);
        debug_assert!(i.is_some(), "an element of the set's domain");
        let mut words = self.words;
        if let Some(i) = i {
            if let Some(word) = words.get_mut(i / 8) {
                let one: u8 = 1;
                *word |= one << (i % 8);
            }
        }
        Self { words }
    }

    /// The number of `x` among the tuples; `None` outside them.
    fn index_of(x: (i32, i32)) -> Option<usize> {
        let (x0, x1) = x;
        if (0..=1).contains(&x0) && (0..=1).contains(&x1) {
            usize::try_from(x0 * 2 + x1).ok()
        } else {
            None
        }
    }

    /// The tuple numbered `i`, the inverse of `index_of`; `None` from 4 on.
    fn element_at(i: usize) -> Option<(i32, i32)> {
        if i >= 4 {
            return None;
        }
        Some((
            i32::try_from(i / 2 % 2).unwrap_or(0),
            i32::try_from(i % 2).unwrap_or(0),
        ))
    }
}
