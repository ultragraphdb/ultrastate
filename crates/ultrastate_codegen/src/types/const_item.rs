// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Location;

use crate::types::const_value::ConstValue;

/// A constant of the specification the generated code uses: its Rust name, its name in the
/// specification, its value, and where the specification declares or defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ConstItem {
    /// The Rust name: `NO_BALLOT`.
    pub name: String,
    /// The name in the specification: `NoBallot`.
    pub tla: String,
    /// The value.
    pub value: ConstValue,
    /// Where the specification declares or defines it.
    pub at: Location,
}
