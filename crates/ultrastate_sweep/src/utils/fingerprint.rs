// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The 64-bit key by which the model checker tells states apart.

use crate::utils::key_hasher::KeyHasher;
use ahash::RandomState;
use dashmap::DashSet;
use std::hash::{BuildHasherDefault, Hash};

/// The seeds of the hash. Fixed, so that a state has the same fingerprint on every thread, in
/// every run and in every replay of its path.
const SEEDS: [u64; 4] = [
    0x6a09_e667_f3bc_c908,
    0xbb67_ae85_84ca_a73b,
    0x3c6e_f372_fe94_f82b,
    0xa54f_f53a_5f1d_36f1,
];

/// The fingerprint of `value`: its hash under fixed seeds.
pub(crate) fn fingerprint<T: Hash + ?Sized>(value: &T) -> u64 {
    RandomState::with_seeds(SEEDS[0], SEEDS[1], SEEDS[2], SEEDS[3]).hash_one(value)
}

/// The hasher of maps and sets keyed by fingerprint: a fingerprint is a hash already, so it is
/// passed through.
pub(crate) type BuildKeyHasher = BuildHasherDefault<KeyHasher>;

/// A set of fingerprints that several threads share.
pub(crate) type KeySet = DashSet<u64, BuildKeyHasher>;
