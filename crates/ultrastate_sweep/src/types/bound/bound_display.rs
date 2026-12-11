// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! A bound written out.

use crate::Bound;
use std::fmt;

impl fmt::Display for Bound {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Bound::States(states) => write!(f, "the bound of {states} states"),
            Bound::Depth(depth) => write!(f, "the bound of depth {depth}"),
            Bound::Time(time) => write!(f, "the time bound of {time:?}"),
        }
    }
}
