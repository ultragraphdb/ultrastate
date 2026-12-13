// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::TlaType;

/// The functions from a finite domain to a finite range: `[Priest -> VoteSlot]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionType {
    domain: Box<TlaType>,
    range: Box<TlaType>,
}

impl FunctionType {
    /// The functions from `domain` to `range`.
    #[must_use]
    pub fn new(domain: TlaType, range: TlaType) -> Self {
        Self {
            domain: Box::new(domain),
            range: Box::new(range),
        }
    }

    /// The domain.
    #[must_use]
    pub fn domain(&self) -> &TlaType {
        &self.domain
    }

    /// The range.
    #[must_use]
    pub fn range(&self) -> &TlaType {
        &self.range
    }
}
