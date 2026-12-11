// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Fingerprints of states: a hash under fixed seeds, the same in every run.

use ahash::{AHasher, RandomState};
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};

const KEY1: u64 = 123_456_789_987_654_321;
const KEY2: u64 = 98_765_432_123_456_789;
const KEY3: u64 = 0;
const KEY4: u64 = 0;

/// The builder of [`stable_hasher`]s, for collections whose iteration
/// order is to be the same in every run.
pub(crate) fn stable_build_hasher() -> RandomState {
    RandomState::with_seeds(KEY1, KEY2, KEY3, KEY4)
}

/// The hasher of fingerprints: ahash under fixed seeds.
pub(crate) fn stable_hasher() -> AHasher {
    stable_build_hasher().build_hasher()
}

/// The fingerprint of a value: its hash under [`stable_hasher`].
pub(crate) fn fingerprint<T: Hash>(value: &T) -> u64 {
    let mut hasher = stable_hasher();
    value.hash(&mut hasher);
    hasher.finish()
}

/// A hasher of fingerprints that keeps the last `u64` written: a
/// fingerprint is a hash already.
#[derive(Default)]
pub(crate) struct FingerprintHasher(u64);

impl Hasher for FingerprintHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = self.0.rotate_left(8) ^ u64::from(*byte);
        }
    }

    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

/// Builds the [`FingerprintHasher`]s of the sets keyed by fingerprint.
pub(crate) type BuildFingerprintHasher = BuildHasherDefault<FingerprintHasher>;
