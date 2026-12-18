// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The representative of a state under symmetry.
//!
//! Symmetry reduction follows stateright's `Representative`
//! (<https://github.com/stateright/stateright>); this implementation is UltraState's own.

/// Maps a state to the one state that stands for its class of symmetric states, such as the
/// state with its interchangeable processes sorted. A run with
/// [`CheckerBuilder::symmetry`](crate::CheckerBuilder::symmetry) visits one state of each class.
pub trait Representative {
    /// The state that stands for `self`'s class.
    #[must_use]
    fn representative(&self) -> Self;
}
