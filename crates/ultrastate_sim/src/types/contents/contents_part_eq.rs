// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Two contents compared.

use crate::Contents;

/// Equal when both are durable or both not, and they hold the same paths,
/// each a directory in both or a file with the same bytes in both.
impl PartialEq for Contents {
    fn eq(&self, other: &Self) -> bool {
        self.durable() == other.durable()
            && self.len() == other.len()
            && (0..self.len())
                .all(|i| self.path(i) == other.path(i) && self.bytes(i) == other.bytes(i))
    }
}

impl Eq for Contents {}
