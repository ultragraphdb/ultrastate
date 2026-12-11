// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A receipt written out.

use crate::Receipt;
use std::fmt;

impl fmt::Display for Receipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "states={}, events={}, steps={}, depth={}, sec={}",
            self.states(),
            self.events(),
            self.steps(),
            self.depth(),
            self.elapsed().as_secs()
        )
    }
}
