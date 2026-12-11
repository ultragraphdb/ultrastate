// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0
//
// Ported from stateright 0.31 (MIT License, Copyright (c) 2018 Jonathan
// Nadal and other Stateright contributors); see LICENSE-stateright.

//! The representative of a state's class under symmetry.

/// Maps a state to the representative of its equivalence class, for
/// symmetry reduction ([`CheckerBuilder::symmetry`](crate::CheckerBuilder::symmetry)):
/// states with the same representative are visited once.
///
/// Typically the representative sorts the state's interchangeable parts
/// with a [`RewritePlan`](crate::RewritePlan) and rewrites the
/// identifiers that refer to them.
pub trait Representative {
    /// The representative of `self`'s class.
    #[must_use]
    fn representative(&self) -> Self;
}
