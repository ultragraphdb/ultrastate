// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::FnGroup;

/// A generated function: its name, its code with its documentation, its group, and whether the
/// crate exports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnItem {
    name: String,
    code: String,
    group: FnGroup,
    public: bool,
}

impl FnItem {
    /// The function `name` printed as `code`, in `group`, exported if `public`.
    #[must_use]
    pub fn new(name: &str, code: String, group: FnGroup, public: bool) -> Self {
        Self {
            name: name.to_owned(),
            code,
            group,
            public,
        }
    }

    /// This function, its code as `rewrite` gives it.
    ///
    /// # Errors
    /// The error of `rewrite`.
    pub(crate) fn rewritten<E>(
        &self,
        rewrite: impl Fn(&str) -> Result<String, E>,
    ) -> Result<Self, E> {
        Ok(Self {
            code: rewrite(&self.code)?,
            ..self.clone()
        })
    }

    /// The function's Rust name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its code, with its documentation.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Its group.
    #[must_use]
    pub fn group(&self) -> FnGroup {
        self.group
    }

    /// Whether the crate exports it.
    #[must_use]
    pub fn is_public(&self) -> bool {
        self.public
    }
}
