// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A dense map indexed by key; a key past the end panics, as a slice's
//! index does.

use crate::DenseNatMap;
use std::ops::{Index, IndexMut};

impl<K, V> Index<K> for DenseNatMap<K, V>
where
    usize: From<K>,
{
    type Output = V;

    fn index(&self, key: K) -> &Self::Output {
        &self.values[usize::from(key)]
    }
}

impl<K, V> IndexMut<K> for DenseNatMap<K, V>
where
    usize: From<K>,
{
    fn index_mut(&mut self, key: K) -> &mut Self::Output {
        &mut self.values[usize::from(key)]
    }
}
