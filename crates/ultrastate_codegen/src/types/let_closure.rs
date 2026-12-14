// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::RustType;

/// A `LET` definition with parameters printed as a closure.
#[derive(Clone)]
pub(crate) struct LetClosure {
    /// The frame the definition was defined in.
    pub frame: usize,
    /// The closure's local.
    pub name: String,
    /// The closure's result type.
    pub ty: RustType,
    /// Each parameter's type, `None` for one the closure does not take: its argument is not
    /// evaluated.
    pub params: Vec<Option<RustType>>,
    /// The type the calls expect.
    pub want: Option<RustType>,
}
