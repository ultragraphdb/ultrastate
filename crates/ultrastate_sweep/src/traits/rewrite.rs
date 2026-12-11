// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A value rewritten by a plan that renames the identifiers in it.

use crate::RewritePlan;

/// Rewrites the identifiers of type `R` in a value by a [`RewritePlan`],
/// for symmetry reduction.
///
/// Scalars and strings are left as they are; containers rewrite their
/// members; [`Id`](crate::Id) is renamed by the plan.
pub trait Rewrite<R> {
    /// The value with each identifier of type `R` rewritten by `plan`.
    #[must_use]
    fn rewrite<S>(&self, plan: &RewritePlan<R, S>) -> Self;
}
