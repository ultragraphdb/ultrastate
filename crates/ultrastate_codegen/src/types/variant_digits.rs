// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The code of one union variant's fields in its index, first field first.
#[derive(Default)]
pub(crate) struct VariantDigits {
    /// Each field's term of the index sum, its digit times its radix.
    pub terms: Vec<String>,
    /// The fields' names, as a pattern binds them.
    pub binds: Vec<String>,
    /// Each field's initializer from a position `r`.
    pub digits: Vec<String>,
    /// The range checks of the integer fields numbered in the variant's arm.
    pub checks: Vec<String>,
    /// The number of the variant's values.
    pub radix: i64,
}
