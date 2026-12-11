// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A dense map collected from values or from pairs of key and value.

use crate::DenseNatMap;

impl<K, V> FromIterator<(K, V)> for DenseNatMap<K, V>
where
    usize: From<K>,
{
    /// The map of the pairs, in any order.
    ///
    /// # Panics
    ///
    /// If the keys are not the naturals `0..n`, each once.
    #[expect(
        clippy::panic,
        reason = "`FromIterator` cannot fail; keys with a gap are a caller's error"
    )]
    fn from_iter<T: IntoIterator<Item = (K, V)>>(iter: T) -> Self {
        let mut pairs: Vec<_> = iter
            .into_iter()
            .map(|(key, value)| (usize::from(key), value))
            .collect();
        pairs.sort_by_key(|(key, _)| *key);
        let values: Vec<V> = pairs
            .into_iter()
            .enumerate()
            .map(|(expected, (index, value))| {
                if index != expected {
                    panic!("Invalid key at index. index={index}, expected_index={expected}");
                }
                value
            })
            .collect();
        Self::from(values)
    }
}

impl<K, V> FromIterator<V> for DenseNatMap<K, V> {
    /// The map of the values, the first at key 0.
    fn from_iter<T: IntoIterator<Item = V>>(iter: T) -> Self {
        Self::from(iter.into_iter().collect::<Vec<V>>())
    }
}
