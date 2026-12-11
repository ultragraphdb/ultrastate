// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A vector clock written out as `<c0, c1, ...>`.

use crate::VectorClock;
use std::fmt::{self, Display, Formatter};

impl Display for VectorClock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("<")?;
        for c in &self.0 {
            write!(f, "{c}, ")?;
        }
        f.write_str("...>")
    }
}
