// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{IntRange, SetDomain};

/// An iterator over the integers of a bound's set, as Rust.
pub(crate) struct BoundIter {
    /// The iterator's code.
    pub code: String,
    /// The least range that holds the values it yields.
    pub range: IntRange,
    /// The values it yields; `None` when one may lie outside `0..64`.
    pub values: Option<SetDomain>,
    /// The domain constant it iterates over, if any.
    pub constant: Option<String>,
}
