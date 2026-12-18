// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! What a draw among several outcomes decides.

/// What a draw among several outcomes decides, which says which answers a
/// scripted chooser tries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Each outcome is its own case, such as which message is delivered
    /// first: every answer is tried, and an answer other than the first is
    /// a departure from the first order, which the order budget bounds.
    Pick,
    /// What a driver does next, such as which operation a client submits:
    /// every answer is tried, and no budget is spent.
    Act,
    /// A size, a length of time or a position: the smallest, the largest
    /// and the middle are tried.
    Size,
    /// Only whether the answer is zero matters, as in `below(8) == 0`: zero
    /// and one are tried.
    Odds,
    /// A length of time the world chooses on its own, such as how long a
    /// device waits before it reports: tried as a size is, and taken as
    /// usual apart from sizes.
    Wait,
}

impl Kind {
    /// The bit of this kind in a set of kinds, as
    /// [`Script::usual_bits`](crate::Script::usual_bits) takes it.
    #[must_use]
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }

    /// How many answers a scripted chooser tries for a draw of `0..n`.
    ///
    /// # Panics
    ///
    /// For a pick or an act among more than `u16::MAX` outcomes, too many
    /// to try each.
    pub(crate) fn answers(self, n: u64) -> u16 {
        match self {
            Self::Pick | Self::Act => {
                assert!(
                    n <= u64::from(u16::MAX),
                    "a draw among {n} outcomes is too many to try each"
                );
                n as u16
            }
            Self::Size | Self::Wait => match n {
                0 | 1 => 1,
                2 => 2,
                _ => 3,
            },
            Self::Odds => n.min(2) as u16,
        }
    }

    /// The value of the `i`th answer to a draw of `0..n`: itself, or for a
    /// size and a wait 0, then `n - 1`, then `n / 2`.
    pub(crate) fn value(self, n: u64, i: u16) -> u64 {
        match (self, i) {
            (Self::Size | Self::Wait, 0) => 0,
            (Self::Size | Self::Wait, 1) => n - 1,
            (Self::Size | Self::Wait, _) => n / 2,
            (Self::Pick | Self::Act | Self::Odds, _) => u64::from(i),
        }
    }

    /// The outcome a draw of `0..n` takes without being asked, when the
    /// script takes this kind as usual: the first of a pick or an act, the
    /// middle of a size or a wait, the common side of odds.
    pub(crate) fn usual(self, n: u64) -> u64 {
        match self {
            Self::Pick | Self::Act => 0,
            Self::Size | Self::Wait => n / 2,
            Self::Odds => u64::from(n > 1),
        }
    }
}
