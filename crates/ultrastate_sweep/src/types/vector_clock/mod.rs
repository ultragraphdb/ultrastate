// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A vector clock: a partial causal order on the events of a distributed
//! system.

mod vector_clock_cmp;
mod vector_clock_display;

use std::cmp::max;

/// A [vector clock](https://en.wikipedia.org/wiki/Vector_clock). Missing
/// components are zero: `<1>` equals `<1, 0>`.
#[derive(Clone, Debug, Default)]
pub struct VectorClock(Vec<u32>);

impl VectorClock {
    /// The clock of all zeros.
    pub fn new() -> Self {
        Self(Vec::new())
    }

    /// The component-wise maximum of `c1` and `c2`.
    pub fn merge_max(c1: &VectorClock, c2: &VectorClock) -> Self {
        let len = max(c1.0.len(), c2.0.len());
        Self(
            (0..len)
                .map(|i| max(c1.component(i), c2.component(i)))
                .collect(),
        )
    }

    /// The clock with component `index` incremented.
    #[must_use]
    pub fn incremented(mut self, index: usize) -> Self {
        if index >= self.0.len() {
            self.0.resize(1 + index, 0);
        }
        self.0[index] += 1;
        self
    }

    /// Component `index`, zero past the end.
    fn component(&self, index: usize) -> u32 {
        self.0.get(index).copied().unwrap_or(0)
    }
}

impl From<Vec<u32>> for VectorClock {
    fn from(components: Vec<u32>) -> Self {
        Self(components)
    }
}
