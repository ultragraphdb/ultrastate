// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (the digest of `longshore_common`),
// Apache-2.0.

//! A digest of a world: 128 bits, equal for two worlds that will behave
//! alike, whatever order of events reached them.
//!
//! The explorer merges states by their digest, so a digest takes
//! everything that can change what happens next and nothing that only
//! records how the world was reached: a log of past events, a count that
//! nothing reads back. A field left out by mistake merges worlds that
//! differ; the merge audit is there to catch that.

mod digester_hasher;

use std::hash::Hash;

/// The prime of the fold.
const PRIME: u64 = 0x0000_0100_0000_01b3;
/// Where the first lane starts.
const START_A: u64 = 0xcbf2_9ce4_8422_2325;
/// Where the second lane starts: any other number.
const START_B: u64 = 0x6a09_e667_f3bc_c908;

/// Folds what it is given into 128 bits, in two lanes, each an FNV-style
/// fold over 64-bit words: the first folds each word mixed by murmur3's
/// fmix64 finalizer, the second each word mixed by splitmix64's. A
/// finalizer spreads each bit of a word over the whole word, so flipping
/// the same bits of two words does not cancel by construction, as flipping
/// the top bit of two raw words does in an FNV fold. It is a
/// [`std::hash::Hasher`], so anything that is [`Hash`] can be added with
/// [`add`](Self::add).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digester {
    a: u64,
    b: u64,
}

impl Default for Digester {
    fn default() -> Self {
        Self::new()
    }
}

impl Digester {
    /// A digester that has been given nothing.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            a: START_A,
            b: START_B,
        }
    }

    /// Add `value`.
    pub fn add<T: Hash + ?Sized>(&mut self, value: &T) {
        value.hash(self);
    }

    /// The 128 bits of everything added so far.
    #[must_use]
    pub const fn digest(&self) -> u128 {
        ((self.a as u128) << 64) | self.b as u128
    }

    /// Fold one word into both lanes.
    const fn word(&mut self, w: u64) {
        self.a = (self.a ^ fmix64(w)).wrapping_mul(PRIME);
        self.b = (self.b ^ splitmix64(w)).wrapping_mul(PRIME);
    }
}

/// Murmur3's fmix64 finalizer.
const fn fmix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    x = (x ^ (x >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

/// The splitmix64 finalizer.
const fn splitmix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}
