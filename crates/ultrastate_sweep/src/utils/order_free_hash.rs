// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The hash of an unordered collection: the same whatever the order its
//! members are iterated in.

use crate::utils::fingerprint::stable_hasher;
use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

thread_local! {
    /// A buffer reused across calls to spare an allocation.
    static BUFFER: RefCell<Vec<u64>> = RefCell::new(Vec::with_capacity(100));
}

/// Writes to `hasher` the stable hash of each member of `members`, sorted.
pub(crate) fn hash_unordered<T: Hash, H: Hasher>(members: impl Iterator<Item = T>, hasher: &mut H) {
    BUFFER.with(|buffer| {
        // A member that is itself an unordered collection finds the buffer
        // borrowed farther up the stack, and uses one of its own.
        let fallback = RefCell::new(Vec::new());
        let mut buffer = buffer
            .try_borrow_mut()
            .unwrap_or_else(|_| fallback.borrow_mut());
        buffer.clear();
        buffer.extend(members.map(|member| {
            let mut inner = stable_hasher();
            member.hash(&mut inner);
            inner.finish()
        }));
        buffer.sort_unstable();
        for hash in buffer.iter() {
            hasher.write_u64(*hash);
        }
    });
}

/// The hash of `value` under the standard library's default hasher, by
/// which unordered collections are ordered.
pub(crate) fn calculate_hash<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}
