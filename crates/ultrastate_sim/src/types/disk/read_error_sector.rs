// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! A sector that fails every read.

/// A bad sector of the file with inode number `ino`.
#[derive(Clone, Copy, Hash)]
pub(super) struct ReadErrorSector {
    pub(super) used: bool,
    pub(super) ino: u64,
    pub(super) sector: u64,
}

impl ReadErrorSector {
    /// A slot that marks nothing.
    pub(super) const EMPTY: Self = Self {
        used: false,
        ino: 0,
        sector: 0,
    };
}
