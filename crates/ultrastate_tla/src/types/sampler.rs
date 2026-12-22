// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A seeded pseudo-random sequence: a 64-bit linear congruential generator, enough to pick
/// sample states reproducibly.
#[derive(Clone, Debug)]
pub struct Sampler(u64);

impl Sampler {
    /// The sequence for `seed` and `stream`, distinct streams starting apart.
    #[must_use]
    pub fn new(seed: u64, stream: u64) -> Self {
        Self(seed ^ stream.wrapping_mul(0x9E37_79B9_7F4A_7C15))
    }

    /// A number below `bound`, which is not 0.
    pub fn below(&mut self, bound: u128) -> u128 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let high = u128::from(self.0 >> 11);
        let low = u128::from(self.0.wrapping_mul(0xD134_2543_DE82_EF95) >> 11);
        ((high << 53) | low) % bound.max(1)
    }
}
