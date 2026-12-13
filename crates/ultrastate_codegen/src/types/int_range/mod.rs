// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod int_range_arith;

/// The values an integer expression may take, `lo..=hi`: what interval arithmetic tracks to
/// prove that every intermediate fits the compute type `i32`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IntRange {
    lo: i64,
    hi: i64,
}

impl IntRange {
    /// `lo..=hi`; the bounds are swapped if `lo > hi`.
    #[must_use]
    pub const fn new(lo: i64, hi: i64) -> Self {
        if lo <= hi {
            Self { lo, hi }
        } else {
            Self { lo: hi, hi: lo }
        }
    }

    /// The single value `value`.
    #[must_use]
    pub fn point(value: i64) -> Self {
        Self::new(value, value)
    }

    /// The least value.
    #[must_use]
    pub fn lo(&self) -> i64 {
        self.lo
    }

    /// The greatest value.
    #[must_use]
    pub fn hi(&self) -> i64 {
        self.hi
    }

    /// The least range holding both `self` and `other`.
    #[must_use]
    pub fn hull(&self, other: &Self) -> Self {
        Self::new(self.lo.min(other.lo), self.hi.max(other.hi))
    }

    /// Whether every value of `other` lies in `self`.
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        self.lo <= other.lo && other.hi <= self.hi
    }

    /// Whether every value fits `i32`, the type expressions compute in.
    #[must_use]
    pub fn fits_i32(&self) -> bool {
        i64::from(i32::MIN) <= self.lo && self.hi <= i64::from(i32::MAX)
    }
}
