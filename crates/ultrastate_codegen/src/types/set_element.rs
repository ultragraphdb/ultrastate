// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntRange;

/// The elements a generated bitset holds, each numbered from 0: the values of a union by its
/// `index`, or the tuples of a product of integer ranges in mixed radix, the last item the
/// lowest digit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SetElement {
    /// The values of the union named.
    Union(String),
    /// The tuples whose items lie in these ranges, in order.
    Tuple(Vec<IntRange>),
}
