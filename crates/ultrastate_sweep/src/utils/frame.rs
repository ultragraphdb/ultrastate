// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from longshore's explorer (`longshore_explore`), Apache-2.0.

//! A decision with answers still to try.

use crate::utils::pos::Pos;
use crate::Decision;

/// A decision with answers still to try: the copy of the quiet point
/// before its step, the answers that step gave before it, and the next
/// answer to try.
pub(crate) struct Frame {
    /// The copy of its quiet point; while `lead`, the nearest copy below
    /// it, from which its quiet point is brought back by running the steps
    /// between them again.
    pub(crate) snap: usize,
    pub(crate) lead: bool,
    /// Where the walk stood at its quiet point.
    pub(crate) q: Pos,
    pub(crate) before: Vec<u16>,
    /// The key of the state that asks the decision.
    pub(crate) key: u128,
    pub(crate) decision: Decision,
    pub(crate) next: u16,
}
