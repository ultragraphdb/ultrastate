// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::BTreeMap;

use ultrastate_tla::Sampler;

/// A place below `len`, which is not 0.
pub(super) fn place(rng: &mut Sampler, len: usize) -> usize {
    usize::try_from(rng.below(len as u128)).unwrap_or_default()
}

/// `items` in an order that `rng` draws.
pub(super) fn shuffled<T>(mut items: Vec<T>, rng: &mut Sampler) -> Vec<T> {
    for last in (1..items.len()).rev() {
        items.swap(last, place(rng, last + 1));
    }
    items
}

/// At most `wanted` of `items`, drawn in turn from those of each kind, so that a rare kind keeps
/// its place beside a frequent one.
pub(super) fn spread<T, K: Ord>(
    items: Vec<T>,
    kind: impl Fn(&T) -> K,
    wanted: usize,
    rng: &mut Sampler,
) -> Vec<T> {
    let mut kinds: BTreeMap<K, Vec<T>> = BTreeMap::new();
    for item in shuffled(items, rng) {
        kinds.entry(kind(&item)).or_default().push(item);
    }
    let mut taken = Vec::new();
    while taken.len() < wanted && !kinds.is_empty() {
        for of_kind in kinds.values_mut() {
            taken.extend(of_kind.pop());
        }
        kinds.retain(|_, of_kind| !of_kind.is_empty());
    }
    taken.truncate(wanted);
    taken
}
