// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::RustType;

/// The function whose body is a `CASE` on its event's tag: each arm becomes a function of its
/// own.
#[derive(Clone)]
pub(crate) struct TopCase {
    /// The function's Rust name.
    pub name: String,
    /// The definition's name.
    pub def_name: String,
    /// The function's parameters: Rust name and type.
    pub params: Vec<(String, RustType)>,
}
