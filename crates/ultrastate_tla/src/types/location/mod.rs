// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod location_display;

/// A place in a specification: the module, and the line and column, both counted from 1; 0 for
/// a place in a module the specification does not hold.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Location {
    module: String,
    line: usize,
    column: usize,
}

impl Location {
    /// The place at `line` and `column` of `module`.
    #[must_use]
    pub fn new(module: &str, line: usize, column: usize) -> Self {
        Self {
            module: module.to_owned(),
            line,
            column,
        }
    }

    /// The module's name.
    #[must_use]
    pub fn module(&self) -> &str {
        &self.module
    }

    /// The line, from 1.
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    /// The column, from 1.
    #[must_use]
    pub fn column(&self) -> usize {
        self.column
    }
}
