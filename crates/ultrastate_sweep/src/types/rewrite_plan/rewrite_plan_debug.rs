// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! A rewrite plan written out as its state.

use crate::RewritePlan;
use std::fmt;

impl<R, S: fmt::Debug> fmt::Debug for RewritePlan<R, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RewritePlan")
            .field("S", self.get_state())
            .finish_non_exhaustive()
    }
}
