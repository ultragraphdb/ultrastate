// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Contents hashed.

use crate::Contents;
use std::hash::{Hash, Hasher};

/// What [`PartialEq`] compares: whether all is durable, and each path with
/// its bytes, in order.
impl Hash for Contents {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.durable().hash(state);
        self.len().hash(state);
        for i in 0..self.len() {
            self.path(i).hash(state);
            self.bytes(i).hash(state);
        }
    }
}
