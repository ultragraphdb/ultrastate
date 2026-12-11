// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! A copy of the world at a quiet point.

use crate::utils::pos::Pos;

/// A copy of the world at a quiet point, where the walk stood there, and
/// how many decisions after it still have answers to try.
pub(crate) struct Snap<C> {
    pub(crate) copy: C,
    pub(crate) pos: Pos,
    pub(crate) refs: u32,
}
