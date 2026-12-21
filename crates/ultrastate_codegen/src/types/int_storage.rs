// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::IntRange;

/// How a generated crate holds integers: the type its fields store them as, `Int`, and the type its
/// expressions compute in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IntStorage {
    /// `Int` is the narrowest signed type, and expressions compute in `i32`.
    #[default]
    Signed,
    /// `Int` is the narrowest unsigned type, up to `u64`, and expressions compute in `i64`: a
    /// field holds values in `0..2^63`.
    Unsigned,
}

impl IntStorage {
    /// The type expressions compute in.
    #[must_use]
    pub fn compute(self) -> &'static str {
        match self {
            Self::Signed => "i32",
            Self::Unsigned => "i64",
        }
    }

    /// Whether every value of `range` fits the type expressions compute in.
    #[must_use]
    pub fn computes(self, range: &IntRange) -> bool {
        match self {
            Self::Signed => range.fits_i32(),
            Self::Unsigned => true,
        }
    }

    /// The narrowest type that stores every value of `range`; `None` when none does.
    #[must_use]
    pub fn narrowest(self, range: &IntRange) -> Option<&'static str> {
        let types: &[(&str, i64, i64)] = match self {
            Self::Signed => &[
                ("i8", -0x80, 0x7f),
                ("i16", -0x8000, 0x7fff),
                ("i32", -0x8000_0000, 0x7fff_ffff),
            ],
            Self::Unsigned => &[
                ("u8", 0, 0xff),
                ("u16", 0, 0xffff),
                ("u32", 0, 0xffff_ffff),
                ("u64", 0, i64::MAX),
            ],
        };
        types
            .iter()
            .find(|(_, lo, hi)| *lo <= range.lo() && range.hi() <= *hi)
            .map(|(name, _, _)| *name)
    }
}
