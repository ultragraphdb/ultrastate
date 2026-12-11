// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The pairs of a dense map, by value.

use std::iter::Enumerate;
use std::marker::PhantomData;
use std::vec::IntoIter;

/// The pairs of key and value of a [`DenseNatMap`](crate::DenseNatMap),
/// in key order.
pub struct DenseNatMapIntoIter<K, V>(Enumerate<IntoIter<V>>, PhantomData<K>);

impl<K, V> DenseNatMapIntoIter<K, V> {
    /// The pairs of `values`, the first at key 0.
    pub(crate) fn new(values: Vec<V>) -> Self {
        Self(values.into_iter().enumerate(), PhantomData)
    }
}

impl<K: From<usize>, V> Iterator for DenseNatMapIntoIter<K, V> {
    type Item = (K, V);

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(index, value)| (K::from(index), value))
    }
}
