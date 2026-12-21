// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The domains a constant holds as a range, as they have too many values to list.

use crate::TypeTable;

/// The most values a generated constant lists.
pub(crate) const MOST_LISTED: usize = 1 << 16;

impl TypeTable {
    /// The least and greatest value of the domain constant `name` when it holds every integer
    /// between them.
    pub(crate) fn span(&self, name: &str) -> Option<(i64, i64)> {
        self.domains.get(name)?.span()
    }

    /// The span of the domain constant `name` when it has more than 65,536 values without a
    /// gap: the crate holds it as a range.
    pub(crate) fn wide_span(&self, name: &str) -> Option<(i64, i64)> {
        let is_wide = self.domains.get(name)?.count() > u128::try_from(MOST_LISTED).ok()?;
        if is_wide { self.span(name) } else { None }
    }
}
