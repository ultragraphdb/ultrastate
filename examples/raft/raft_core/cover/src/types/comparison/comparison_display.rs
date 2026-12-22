// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A comparison written out.

use crate::Comparison;
use std::fmt;

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "reachable: {}\nreachable and not covered: {}\nkept and not reachable: {}",
            self.reachable(),
            self.not_covered(),
            self.not_reachable()
        )
    }
}
