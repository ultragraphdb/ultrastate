// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The `eventually` properties no state of a path has satisfied yet.

/// One bit for each property, by its index in the model's properties: set
/// while the property is an `eventually` property that no state of the
/// path has satisfied. Sets built by inserting the same bits are equal and
/// hash alike.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct EventuallyBits(Vec<u64>);

impl EventuallyBits {
    /// Sets the bit of property `index`.
    pub(crate) fn insert(&mut self, index: usize) {
        let (word, bit) = (index / 64, index % 64);
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        self.0[word] |= 1 << bit;
    }

    /// Whether no bit is set.
    pub(crate) fn is_clear(&self) -> bool {
        self.0.iter().all(|word| *word == 0)
    }

    /// Whether the bit of property `index` is set.
    pub(crate) fn contains(&self, index: usize) -> bool {
        self.0
            .get(index / 64)
            .is_some_and(|word| word & (1 << (index % 64)) != 0)
    }
}
