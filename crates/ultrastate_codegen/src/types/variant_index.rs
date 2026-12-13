// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The arms one union variant adds to `index` and `from_index`, and the number of its values.
pub(crate) struct VariantIndex {
    /// The arm of `index`.
    pub to_arm: String,
    /// The arm of `from_index`.
    pub from_arm: String,
    /// The number of the variant's values.
    pub count: i64,
}
