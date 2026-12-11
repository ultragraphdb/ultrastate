// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! [`Rewrite`] for the standard library's scalars and containers.

use crate::{Rewrite, RewritePlan};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// Scalars hold no identifier: rewriting clones them.
macro_rules! impl_noop_rewrite {
    ( $( $t:ty ),* ) => {
        $(
            impl<R> Rewrite<R> for $t {
                #[inline]
                fn rewrite<S>(&self, _: &RewritePlan<R, S>) -> Self {
                    self.clone()
                }
            }
        )*
    }
}

impl_noop_rewrite![
    (),
    bool,
    char,
    f32,
    f64,
    i8,
    i16,
    i32,
    i64,
    isize,
    &'static str,
    u8,
    u16,
    u32,
    u64,
    usize,
    String
];

impl<R, T0, T1> Rewrite<R> for (T0, T1)
where
    T0: Rewrite<R>,
    T1: Rewrite<R>,
{
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        (self.0.rewrite(plan), self.1.rewrite(plan))
    }
}

impl<R, T: Rewrite<R>> Rewrite<R> for Arc<T> {
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        Arc::new((**self).rewrite(plan))
    }
}

impl<R, K, V> Rewrite<R> for BTreeMap<K, V>
where
    K: Ord + Rewrite<R>,
    V: Rewrite<R>,
{
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter()
            .map(|(k, v)| (k.rewrite(plan), v.rewrite(plan)))
            .collect()
    }
}

impl<R, V: Ord + Rewrite<R>> Rewrite<R> for BTreeSet<V> {
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter().map(|x| x.rewrite(plan)).collect()
    }
}

impl<R, T: Rewrite<R>> Rewrite<R> for Option<T> {
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.as_ref().map(|v| v.rewrite(plan))
    }
}

impl<R, V: Rewrite<R>> Rewrite<R> for Vec<V> {
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter().map(|x| x.rewrite(plan)).collect()
    }
}

impl<R, V: Rewrite<R>> Rewrite<R> for VecDeque<V> {
    #[inline]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self {
        self.iter().map(|x| x.rewrite(plan)).collect()
    }
}
