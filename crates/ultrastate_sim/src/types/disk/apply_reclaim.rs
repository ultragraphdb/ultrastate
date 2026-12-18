// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's simulator (`longshore_common::sim`), Apache-2.0;
// see NOTICE.

//! What applying a change to a directory left to reclaim.

/// The inode a durable name named before a change replaced it, and whether
/// every inode has to be looked at because names under a directory went.
#[derive(Clone, Copy)]
pub(super) struct ApplyReclaim {
    pub(super) overwritten: Option<usize>,
    pub(super) scan_all: bool,
}

impl ApplyReclaim {
    /// Nothing to reclaim.
    pub(super) const NONE: Self = Self {
        overwritten: None,
        scan_all: false,
    };
}
