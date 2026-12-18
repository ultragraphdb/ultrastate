// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! Where the last misdirected operations of one kind went.

/// Where the last eight misdirected operations of one kind went, each its
/// offset in its file and its length, and how many there have been.
#[derive(Clone, Copy)]
pub(super) struct Misplaced {
    at: [(u64, u64); 8],
    count: u64,
}

impl Misplaced {
    /// None yet.
    pub(super) const NONE: Self = Self {
        at: [(0, 0); 8],
        count: 0,
    };

    /// One more, at `off`, of `len` bytes.
    pub(super) fn note(&mut self, off: u64, len: u64) {
        let kept = self.at.len() as u64;
        self.at[(self.count % kept) as usize] = (off, len);
        self.count += 1;
    }

    /// How many there have been.
    pub(super) const fn count(&self) -> u64 {
        self.count
    }

    /// The `n`-th (from 0), while it is among the last eight.
    pub(super) fn get(&self, n: u64) -> Option<(u64, u64)> {
        let kept = self.at.len() as u64;
        let recent = n < self.count && self.count - n <= kept;
        recent.then(|| self.at[(n % kept) as usize])
    }
}
