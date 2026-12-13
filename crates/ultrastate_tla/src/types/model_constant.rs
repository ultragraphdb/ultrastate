// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// A constant of the model and the value its configuration gives it, as `tla-rs` prints it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelConstant {
    name: String,
    value: String,
}

impl ModelConstant {
    /// The constant `name` bound to `value`.
    #[must_use]
    pub fn new(name: &str, value: &str) -> Self {
        Self {
            name: name.to_owned(),
            value: value.to_owned(),
        }
    }

    /// The constant's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its value, as `tla-rs` prints it; `<- Def` for a constant the configuration replaces by a
    /// definition.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for ModelConstant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)
    }
}
