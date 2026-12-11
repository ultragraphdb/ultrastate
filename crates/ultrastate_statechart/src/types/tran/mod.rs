// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The identity of a transition or a branch.

/// The identity of a transition or of a branch: the index of its row in
/// its machine's graph.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Tran(u16);

impl Tran {
    /// The identity of row `row`.
    #[must_use]
    pub const fn at(row: u16) -> Tran {
        Tran(row)
    }

    /// The row.
    #[must_use]
    pub const fn row(self) -> u16 {
        self.0
    }
}
