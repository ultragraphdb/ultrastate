// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntSet;

impl FromIterator<i64> for IntSet {
    /// The set of `values`, in any order, repeats included.
    fn from_iter<I: IntoIterator<Item = i64>>(values: I) -> Self {
        Self::joined(values.into_iter().map(|value| (value, value)).collect())
    }
}

impl From<Vec<i64>> for IntSet {
    /// The set of `values`, in any order, repeats included.
    fn from(values: Vec<i64>) -> Self {
        values.into_iter().collect()
    }
}
