// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::ValueKey;

/// Equal fingerprints and values `tla-rs` finds equal. Values `tla-rs` cannot compare, as an
/// integer and a string, are unequal; their fingerprints differ in all but a collision.
impl PartialEq for ValueKey {
    fn eq(&self, other: &Self) -> bool {
        self.fingerprint() == other.fingerprint()
            && self.value().equals(other.value()).unwrap_or(false)
    }
}

impl Eq for ValueKey {}
