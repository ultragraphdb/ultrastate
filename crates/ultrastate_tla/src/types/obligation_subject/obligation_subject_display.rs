// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::ObligationSubject;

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
