// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The names of the private methods of a union's index.
pub(crate) struct IndexNames {
    /// The method that decodes a position, which `from_index` checks once.
    pub decode: String,
    /// For each variant, in their order, the method that numbers it and the one that decodes it.
    pub per_variant: Vec<(String, String)>,
}
