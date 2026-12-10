// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The empty graph as the default.

use crate::Graph;

impl<const N: usize> Default for Graph<N> {
    fn default() -> Self {
        Self::new()
    }
}
