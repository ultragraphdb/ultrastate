// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The hasher of a set of fingerprints.

use std::hash::Hasher;

/// Hashes a fingerprint to itself; a fingerprint is spread over its 64 bits already.
#[derive(Default)]
pub(crate) struct KeyHasher {
    key: u64,
}

impl Hasher for KeyHasher {
    fn finish(&self) -> u64 {
        self.key
    }

    /// Folds bytes into the key. A set of fingerprints hashes only `u64`s, which
    /// [`KeyHasher::write_u64`] takes whole; this serves any other use.
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.key = self.key.rotate_left(8) ^ u64::from(byte);
        }
    }

    fn write_u64(&mut self, key: u64) {
        self.key = key;
    }
}
