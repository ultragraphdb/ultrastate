// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// What an obligation is about: an arm of `Step`, by its tag, or an operator an arm calls,
/// checked on its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ObligationSubject {
    /// The arm for events tagged with the tag.
    Arm(String),
    /// An operator called with `s` alone, checked over the fields it reads.
    Operator {
        /// The operator's name.
        operator: String,
        /// The tag of the arm that calls it.
        arm: String,
    },
}

impl fmt::Display for ObligationSubject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arm(tag) => write!(f, "the arm {tag}"),
            Self::Operator { operator, arm } => {
                write!(f, "the operator {operator}, called by the arm {arm}")
            }
        }
    }
}
