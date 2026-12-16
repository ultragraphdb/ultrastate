// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntRange;

/// The values the elements of a set of integers may take, each in `0..64`, the bits of the
/// widest `Set`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SetDomain(u64);

impl SetDomain {
    /// The domain of the empty set: no value.
    pub const EMPTY: Self = Self(0);

    /// The domain of `values`; `None` when one lies outside `0..64`.
    #[must_use]
    pub fn of(values: impl IntoIterator<Item = i64>) -> Option<Self> {
        values.into_iter().try_fold(Self::EMPTY, |all, value| {
            let bit = 1_u64.checked_shl(u32::try_from(value).ok()?)?;
            Some(Self(all.0 | bit))
        })
    }

    /// The domain of every integer of `range`; `None` when one lies outside `0..64`.
    #[must_use]
    pub fn of_range(range: IntRange) -> Option<Self> {
        let bits = IntRange::new(0, 63);
        if bits.contains(&range) {
            Self::of(range.lo()..=range.hi())
        } else {
            None
        }
    }

    /// The values, ascending.
    #[must_use]
    pub fn values(&self) -> Vec<i64> {
        (0..64).filter(|x| (self.0 >> x) & 1 == 1).collect()
    }

    /// The least range holding every value; `0..=0` for no value.
    #[must_use]
    pub fn hull(&self) -> IntRange {
        let values = self.values();
        match (values.first(), values.last()) {
            (Some(lo), Some(hi)) => IntRange::new(*lo, *hi),
            _ => IntRange::point(0),
        }
    }

    /// The values of `self` and of `other`.
    #[must_use]
    pub fn join(&self, other: &Self) -> Self {
        Self(self.0 | other.0)
    }

    /// The number of values.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values().len()
    }

    /// Whether there is no value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }
}
