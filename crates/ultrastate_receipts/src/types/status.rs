// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Display, Formatter};

/// What the comparison of a record with the checkout found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Status {
    /// Every thing it names has the value of the checkout, and it names what it must.
    Current,
    /// Its last line does not hold the SHA-256 of its text.
    Edited,
    /// The checkout differs from what it names, or it names too much or too little.
    Stale,
    /// The receipt does not exist.
    Missing,
    /// A proof's folder holds no record.
    Unchecked,
    /// The example has no proof's folder.
    NoProof,
}

impl Status {
    /// The status as the report writes it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Edited => "edited",
            Self::Stale => "stale",
            Self::Missing => "missing",
            Self::Unchecked => "unchecked",
            Self::NoProof => "none",
        }
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
