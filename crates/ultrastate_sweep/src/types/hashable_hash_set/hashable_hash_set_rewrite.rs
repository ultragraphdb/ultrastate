// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A hashable hash set rewritten member by member.

use crate::{HashableHashSet, Rewrite, RewritePlan};
use std::hash::Hash;

impl<R, V: Eq + Hash + Rewrite<R>> Rewrite<R> for HashableHashSet<V> {
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter().map(|x| x.rewrite(plan)).collect()
    }
}
