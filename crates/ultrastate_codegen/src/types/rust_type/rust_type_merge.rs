// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{GenError, RustType};

impl RustType {
    /// The type of a value that is either of `self` or of `other`, as the branches of an `IF`
    /// or the fields of two record literals: an unknown part takes the other's, two integer
    /// ranges join, and a set literal takes the domain of the other set.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the two types differ otherwise.
    pub fn merge(&self, other: &Self) -> Result<Self, GenError> {
        match (self, other) {
            (Self::Unknown, known) | (known, Self::Unknown) => Ok(known.clone()),
            (Self::Opt(a), Self::Opt(b)) => Ok(Self::Opt(Box::new(a.merge(b)?))),
            (Self::Bits(a), Self::Bits(b)) if a.is_empty() => Ok(Self::Bits(b.clone())),
            (Self::Bits(a), Self::Bits(b)) if b.is_empty() => Ok(Self::Bits(a.clone())),
            (Self::Int(a), Self::Int(b)) => Ok(Self::Int(a.hull(b))),
            (a, b) if a == b => Ok(a.clone()),
            (a, b) => Err(GenError::unsupported(
                format!("a value of the types {a:?} and {b:?}"),
                None,
            )),
        }
    }
}
