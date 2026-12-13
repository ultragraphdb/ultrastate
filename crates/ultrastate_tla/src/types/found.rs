// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// What a search over the indexes `0..count` found.
pub(crate) struct Found<F, S> {
    /// The failure at the smallest failing index, with that index.
    pub failure: Option<(u64, F)>,
    /// Each worker's accumulator.
    pub states: Vec<S>,
}
