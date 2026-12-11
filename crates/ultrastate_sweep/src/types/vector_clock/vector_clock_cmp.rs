// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! Vector clocks hashed, compared and partially ordered, trailing zeros
//! ignored.

use crate::VectorClock;
use std::cmp::{max, Ordering};
use std::hash::{Hash, Hasher};

impl Hash for VectorClock {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let cutoff = self.0.iter().rposition(|c| *c != 0).map_or(0, |i| i + 1);
        self.0[..cutoff].hash(state);
    }
}

impl PartialEq for VectorClock {
    fn eq(&self, rhs: &Self) -> bool {
        (0..max(self.0.len(), rhs.0.len())).all(|i| self.component(i) == rhs.component(i))
    }
}

impl Eq for VectorClock {}

impl PartialOrd for VectorClock {
    /// `Less` or `Greater` if every component is that or equal, `Equal` if
    /// all are equal, and `None` if one component is less and another
    /// greater.
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        let mut expected = Ordering::Equal;
        for i in 0..max(self.0.len(), rhs.0.len()) {
            let ordering = self.component(i).cmp(&rhs.component(i));
            if expected == Ordering::Equal {
                expected = ordering;
            } else if ordering != expected && ordering != Ordering::Equal {
                return None;
            }
        }
        Some(expected)
    }
}
