// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// The value a model gives a constant that the generated code uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConstValue {
    /// An integer: a `pub const` of the crate.
    Int(i64),
    /// A boolean: folded into the code, so no switch the model fixed stays in it.
    Bool(bool),
}
