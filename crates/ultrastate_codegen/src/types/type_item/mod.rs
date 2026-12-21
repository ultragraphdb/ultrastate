// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

/// A generated type as code: its definition with its getters, and its other `impl` blocks and
/// companion types, each with the suffix of the file it takes in the multi-file layout (`from`,
/// `index`, `case`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeItem {
    name: String,
    def: String,
    impls: Vec<(String, String)>,
    /// The public type each file suffix defines, if any.
    defines: Vec<(String, String)>,
}

impl TypeItem {
    /// The type `name` defined by `def`, without other `impl` blocks.
    #[must_use]
    pub fn new(name: &str, def: String) -> Self {
        Self {
            name: name.to_owned(),
            def,
            impls: Vec::new(),
            defines: Vec::new(),
        }
    }

    /// This type, each of its texts as `rewrite` gives it.
    ///
    /// # Errors
    /// The first error of `rewrite`.
    pub(crate) fn rewritten<E>(
        &self,
        rewrite: impl Fn(&str) -> Result<String, E>,
    ) -> Result<Self, E> {
        let impls = self.impls.iter();
        Ok(Self {
            name: self.name.clone(),
            def: rewrite(&self.def)?,
            impls: impls
                .map(|(suffix, code)| Ok((suffix.clone(), rewrite(code)?)))
                .collect::<Result<_, E>>()?,
            defines: self.defines.clone(),
        })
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

    /// The public type the file of suffix `suffix` defines, if any.
    #[must_use]
    pub fn defined(&self, suffix: &str) -> Option<&str> {
        self.defines
            .iter()
            .find(|(s, _)| s == suffix)
            .map(|(_, name)| name.as_str())
    }

    /// Adds `code`, which defines the public type `name`, as the file of suffix `suffix`.
    pub fn add_type(&mut self, suffix: &str, name: &str, code: &str) {
        self.add_impl(suffix, code);
        self.defines.push((suffix.to_owned(), name.to_owned()));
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
