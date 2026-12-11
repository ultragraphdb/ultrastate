// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Fingerprints of states: a hash under fixed seeds, the same in every run.

use ahash::RandomState;
use std::hash::{BuildHasherDefault, Hash, Hasher};

const KEY1: u64 = 123_456_789_987_654_321;
const KEY2: u64 = 98_765_432_123_456_789;
const KEY3: u64 = 0;
const KEY4: u64 = 0;

/// The builder of the hashers of fingerprints, ahash under fixed seeds;
/// also the hasher of collections whose iteration order is to be the same
/// in every run.
pub(crate) fn stable_build_hasher() -> RandomState {
    RandomState::with_seeds(KEY1, KEY2, KEY3, KEY4)
}

/// The fingerprint of a value: its hash under [`stable_build_hasher`].
pub(crate) fn fingerprint<T: Hash>(value: &T) -> u64 {
    stable_build_hasher().hash_one(value)
}

/// A hasher of fingerprints that keeps the last `u64` written: a
/// fingerprint is a hash already.
#[derive(Default)]
pub(crate) struct FingerprintHasher(u64);

impl Hasher for FingerprintHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    /// Never called: a set keyed by fingerprint hashes `u64`s only.
    fn write(&mut self, _: &[u8]) {
        unreachable!("a fingerprint is hashed whole, as a u64");
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

/// Builds the [`FingerprintHasher`]s of the sets keyed by fingerprint.
pub(crate) type BuildFingerprintHasher = BuildHasherDefault<FingerprintHasher>;
