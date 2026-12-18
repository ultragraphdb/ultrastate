// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A fault placed on one operation.

use crate::PlacedFault;

/// `fault`, placed on operation `op`; `used` once it struck.
#[derive(Clone, Copy, Hash)]
pub(super) struct PlacedEntry {
    pub(super) op: u64,
    pub(super) fault: PlacedFault,
    pub(super) used: bool,
}

impl PlacedEntry {
    /// A slot that places nothing.
    pub(super) const EMPTY: Self = Self {
        op: 0,
        fault: PlacedFault::Fail,
        used: true,
    };
}
