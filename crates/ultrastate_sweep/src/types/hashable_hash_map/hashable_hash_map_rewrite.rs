// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A hashable hash map rewritten entry by entry.

use crate::{HashableHashMap, Rewrite, RewritePlan};
use std::hash::Hash;

impl<R, K, V> Rewrite<R> for HashableHashMap<K, V>
where
    K: Eq + Hash + Rewrite<R>,
    V: Eq + Hash + Rewrite<R>,
{
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter()
            .map(|(k, v)| (k.rewrite(plan), v.rewrite(plan)))
            .collect()
    }
}
