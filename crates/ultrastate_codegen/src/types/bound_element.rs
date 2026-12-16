// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{IntRange, RustType};

/// What a quantifier binds a local to.
pub(crate) enum BoundElement {
    /// A value of this type.
    One(RustType),
    /// A tuple whose items lie in these ranges, read as `x[i]`.
    Tuple(Vec<IntRange>),
}
