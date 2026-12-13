// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntRange;

impl IntRange {
    /// The values of `a + b` for `a` in `self` and `b` in `other`; `None` past `i64`.
    #[must_use]
    pub fn add(&self, other: &Self) -> Option<Self> {
        Some(Self::new(
            self.lo.checked_add(other.lo)?,
            self.hi.checked_add(other.hi)?,
        ))
    }

    /// The values of `a - b`; `None` past `i64`.
    #[must_use]
    pub fn sub(&self, other: &Self) -> Option<Self> {
        Some(Self::new(
            self.lo.checked_sub(other.hi)?,
            self.hi.checked_sub(other.lo)?,
        ))
    }

    /// The values of `a * b`: the least and greatest product of the bounds; `None` past `i64`.
    #[must_use]
    pub fn mul(&self, other: &Self) -> Option<Self> {
        let products = [
            self.lo.checked_mul(other.lo)?,
            self.lo.checked_mul(other.hi)?,
            self.hi.checked_mul(other.lo)?,
            self.hi.checked_mul(other.hi)?,
        ];
        Self::spanning(&products)
    }

    /// The values of `-a`; `None` past `i64`.
    #[must_use]
    pub fn neg(&self) -> Option<Self> {
        Some(Self::new(self.hi.checked_neg()?, self.lo.checked_neg()?))
    }

    /// The values of `a % b` as TLA+ defines it, for a divisor `b >= 1`: `0..=b - 1`, and `a`
    /// itself when `a` is already in that range. `None` when `b` may be zero or negative.
    #[must_use]
    pub fn rem(&self, divisor: &Self) -> Option<Self> {
        if divisor.lo < 1 {
            return None;
        }
        if self.lo >= 0 && self.hi < divisor.lo {
            return Some(*self);
        }
        Some(Self::new(0, divisor.hi - 1))
    }

    /// The values of `a \div b` as TLA+ defines it, the floor of `a / b`, for a divisor
    /// `b >= 1`: the least and greatest quotient of the bounds. `None` when `b` may be zero or
    /// negative.
    #[must_use]
    pub fn div(&self, divisor: &Self) -> Option<Self> {
        if divisor.lo < 1 {
            return None;
        }
        let quotients = [
            self.lo.div_euclid(divisor.lo),
            self.lo.div_euclid(divisor.hi),
            self.hi.div_euclid(divisor.lo),
            self.hi.div_euclid(divisor.hi),
        ];
        Self::spanning(&quotients)
    }

    /// The least range holding `values`; `None` for no values.
    fn spanning(values: &[i64]) -> Option<Self> {
        let lo = values.iter().copied().min()?;
        let hi = values.iter().copied().max()?;
        Some(Self::new(lo, hi))
    }
}
