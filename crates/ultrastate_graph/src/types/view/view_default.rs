// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The view that shows everything, as the default.

use crate::View;

impl Default for View<'_> {
    fn default() -> Self {
        Self::new()
    }
}
