// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The plan that sorts a sequence of values indexed by identifier.

use crate::{DenseNatMap, Rewrite, RewritePlan};
use std::ops::Index;

impl<R, V> From<DenseNatMap<R, V>> for RewritePlan<R, DenseNatMap<R, R>>
where
    R: From<usize> + Copy,
    usize: From<R>,
    V: Ord,
{
    fn from(s: DenseNatMap<R, V>) -> Self {
        Self::from_values_to_sort(s.values())
    }
}

impl<R, V> From<&DenseNatMap<R, V>> for RewritePlan<R, DenseNatMap<R, R>>
where
    R: From<usize> + Copy,
    usize: From<R>,
    V: Ord,
{
    fn from(s: &DenseNatMap<R, V>) -> Self {
        Self::from_values_to_sort(s.values())
    }
}

impl<R> RewritePlan<R, DenseNatMap<R, R>>
where
    R: From<usize> + Copy,
    usize: From<R>,
{
    /// The plan that renames identifier `i` to the position of the `i`th
    /// value of `to_sort` once sorted (stably).
    pub fn from_values_to_sort<'a, V>(to_sort: impl IntoIterator<Item = &'a V>) -> Self
    where
        V: 'a + Ord,
    {
        // [B, C, A] -> [(0, B), (1, C), (2, A)]
        let mut by_value = to_sort.into_iter().enumerate().collect::<Vec<_>>();
        // -> [(2, A), (0, B), (1, C)]
        by_value.sort_by_key(|(_, value)| *value);
        // -> [(0, (2, A)), (1, (0, B)), (2, (1, C))]
        let mut ranked: Vec<_> = by_value.iter().enumerate().collect();
        // -> [(1, (0, B)), (2, (1, C)), (0, (2, A))]
        ranked.sort_by_key(|(_, (index, _))| index);
        let map: DenseNatMap<R, R> = ranked
            .iter()
            .map(|(rank, _)| R::from(*rank))
            .collect::<Vec<R>>()
            .into();
        RewritePlan::new(map, |&x, s| s[x])
    }

    /// `indexed` with its members reordered by the plan: the member at
    /// identifier `i` moves to the plan's new name for `i`, and each member
    /// is rewritten by the plan.
    pub fn reindex<C>(&self, indexed: &C) -> C
    where
        C: Index<usize> + FromIterator<C::Output>,
        C::Output: Rewrite<R> + Sized,
    {
        let mut inverse = self
            .get_state()
            .iter()
            .map(|(old, &new)| (new, old))
            .collect::<Vec<_>>();
        inverse.sort_by_key(|(new, _)| usize::from(*new));
        inverse
            .iter()
            .map(|(_, old)| indexed[usize::from(*old)].rewrite(self))
            .collect::<C>()
    }
}
