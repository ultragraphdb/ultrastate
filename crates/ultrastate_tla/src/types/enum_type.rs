// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A finite set of strings, in the order the specification writes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumType {
    name: Option<String>,
    values: Vec<String>,
}

impl EnumType {
    /// The strings `values`, named by `name` if a definition names them.
    #[must_use]
    pub fn new(name: Option<&str>, values: Vec<String>) -> Self {
        Self {
            name: name.map(str::to_owned),
            values,
        }
    }

    /// The definition that names the set.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The strings, in the specification's order.
    #[must_use]
    pub fn values(&self) -> &[String] {
        &self.values
    }
}
