// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Sets of fairness classes as bit masks: bit `i` of word `i / 64` is the
//! model's `i`th class.

/// Adds the class `bit` to `mask`.
pub(super) fn set(mask: &mut [u64], bit: usize) {
    mask[bit / 64] |= 1 << (bit % 64);
}

/// Whether `mask` holds the class `bit`.
pub(super) fn has(mask: &[u64], bit: usize) -> bool {
    mask[bit / 64] & (1 << (bit % 64)) != 0
}

/// Adds the classes of `from` to `into`.
pub(super) fn or_into(into: &mut [u64], from: &[u64]) {
    for (word, other) in into.iter_mut().zip(from) {
        *word |= other;
    }
}

/// Keeps in `into` only the classes of `from`.
pub(super) fn and_into(into: &mut [u64], from: &[u64]) {
    for (word, other) in into.iter_mut().zip(from) {
        *word &= other;
    }
}

/// Whether `mask` holds no class.
pub(super) fn is_empty(mask: &[u64]) -> bool {
    mask.iter().all(|word| *word == 0)
}

/// Whether `a` and `b` hold a class in common.
pub(super) fn meets(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).any(|(x, y)| x & y != 0)
}

/// The classes in `a` and in `b` but not in `without`.
pub(super) fn both_but(a: &[u64], b: &[u64], without: &[u64]) -> Vec<u64> {
    a.iter()
        .zip(b)
        .zip(without)
        .map(|((x, y), z)| x & y & !z)
        .collect()
}
