// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! Where the walk stood at a quiet point.

use crate::Seen;

/// Where the walk stood at a quiet point: how many answers it had given,
/// how many quiet points it had passed, the digest and what was seen
/// there, and the steps taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Pos {
    pub(crate) path: usize,
    pub(crate) quiets: usize,
    pub(crate) quiet: u128,
    pub(crate) seen: Seen,
    pub(crate) steps: u32,
}
