// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A plan that renames identifiers, for symmetry reduction.

mod rewrite_plan_debug;
mod rewrite_plan_sort;

/// Renames values of type `R` by a function of state `S`: typically a
/// permutation of the identifiers of interchangeable parts, found by
/// sorting them ([`RewritePlan::from_values_to_sort`]).
pub struct RewritePlan<R, S> {
    s: S,
    f: fn(&R, &S) -> R,
}

impl<R, S> RewritePlan<R, S> {
    /// A plan renaming `x` to `f(x, &s)`.
    pub fn new(s: S, f: fn(&R, &S) -> R) -> Self {
        Self { s, f }
    }

    /// The new name of `x`.
    pub fn rewrite(&self, x: &R) -> R {
        (self.f)(x, &self.s)
    }

    /// The plan's state.
    pub fn get_state(&self) -> &S {
        &self.s
    }
}
