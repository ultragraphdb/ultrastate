// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A map whose keys are the naturals from zero up, stored as a vector.

mod dense_nat_map_from;
mod dense_nat_map_index;
mod dense_nat_map_rewrite;

use crate::DenseNatMapIntoIter;
use std::marker::PhantomData;

/// A map whose keys convert to the naturals `0..len`, each present: a
/// vector indexed by key. Iteration is in key order.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct DenseNatMap<K, V> {
    values: Vec<V>,
    _key: PhantomData<K>,
}

impl<K, V> DenseNatMap<K, V> {
    /// An empty map.
    pub fn new() -> Self {
        Self::from(Vec::new())
    }

    /// The value at `key`, if `key` is below the length.
    pub fn get(&self, key: K) -> Option<&V>
    where
        usize: From<K>,
    {
        self.values.get(usize::from(key))
    }

    /// Replaces the value at `key`, returning the old one, or appends a
    /// value if `key` equals the length.
    ///
    /// # Panics
    ///
    /// If `key` exceeds the length: the keys would have a gap.
    #[expect(
        clippy::panic,
        reason = "as `Vec::insert`, a key past the end is a caller's error"
    )]
    pub fn insert(&mut self, key: K, value: V) -> Option<V>
    where
        usize: From<K>,
    {
        let index = usize::from(key);
        let len = self.values.len();
        if index > len {
            panic!("Out of bounds. index={index}, len={len}");
        }
        if index == len {
            self.values.push(value);
            return None;
        }
        Some(std::mem::replace(&mut self.values[index], value))
    }

    /// The pairs of key and value, in key order.
    pub fn iter(&self) -> impl Iterator<Item = (K, &V)>
    where
        K: From<usize>,
    {
        self.values
            .iter()
            .enumerate()
            .map(|(index, value)| (K::from(index), value))
    }

    /// The number of keys.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether the map has no key.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The values, in key order.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.values.iter()
    }
}

impl<K, V> Default for DenseNatMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> From<Vec<V>> for DenseNatMap<K, V> {
    fn from(values: Vec<V>) -> Self {
        Self {
            values,
            _key: PhantomData,
        }
    }
}

impl<K: From<usize>, V> IntoIterator for DenseNatMap<K, V> {
    type Item = (K, V);
    type IntoIter = DenseNatMapIntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        DenseNatMapIntoIter::new(self.values)
    }
}
