// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Bounds written out, as a receipt names them.

use crate::Bounds;
use std::fmt;

impl fmt::Display for Bounds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "faults={}, orders=", self.fault_budget())?;
        match self.order_budget() {
            Some(n) => write!(f, "{n}")?,
            None => f.write_str("any")?,
        }
        write!(
            f,
            ", depth={}, states={}, sec={}",
            self.depth_max(),
            self.states_max(),
            self.time_limit().as_secs()
        )
    }
}
