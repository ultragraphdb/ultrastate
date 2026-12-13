// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// Where a generated function belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FnGroup {
    /// `step`.
    Step,
    /// An arm of `step`: a function per tag of its top-level `CASE`.
    Arm,
    /// Another operator.
    Op,
}
