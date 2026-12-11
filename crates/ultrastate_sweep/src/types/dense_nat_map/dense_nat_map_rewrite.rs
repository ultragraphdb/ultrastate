// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A dense map rewritten: its keys and values rewritten, then sorted by
//! key.

use crate::{DenseNatMap, Rewrite, RewritePlan};

impl<R, K, V> Rewrite<R> for DenseNatMap<K, V>
where
    K: From<usize> + Rewrite<R>,
    V: Rewrite<R>,
    usize: From<K>,
{
    /// The map with each key and value rewritten. A key of a type other than
    /// `R` rewrites to itself, so the map is reindexed only when its keys
    /// are the identifiers the plan renames.
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter()
            .map(|(k, v)| (k.rewrite(plan), v.rewrite(plan)))
            .collect()
    }
}
