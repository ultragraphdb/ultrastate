// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A generated type as code: its definition with its getters, and its other `impl` blocks, each
/// with the suffix of the file it takes in the multi-file layout (`from`, `index`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeItem {
    name: String,
    def: String,
    impls: Vec<(String, String)>,
}

impl TypeItem {
    /// The type `name` defined by `def`, without other `impl` blocks.
    #[must_use]
    pub fn new(name: &str, def: String) -> Self {
        Self {
            name: name.to_owned(),
            def,
            impls: Vec::new(),
        }
    }

    /// The type's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The definition, with the getters of a struct.
    #[must_use]
    pub fn def(&self) -> &str {
        &self.def
    }

    /// The other `impl` blocks, by file suffix.
    #[must_use]
    pub fn impls(&self) -> &[(String, String)] {
        &self.impls
    }

    /// Adds `code` to the `impl` blocks of file suffix `suffix`, after any it holds.
    pub fn add_impl(&mut self, suffix: &str, code: &str) {
        if let Some((_, all)) = self.impls.iter_mut().find(|(s, _)| s == suffix) {
            all.push('\n');
            all.push_str(code);
        } else {
            self.impls.push((suffix.to_owned(), code.to_owned()));
        }
    }
}
