// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt::{self, Display, Formatter};

use crate::Kind;

/// One line of a record: a thing it depends on, by kind and name, and its value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamedLine {
    kind: Kind,
    name: String,
    value: String,
}

impl NamedLine {
    /// The line that names `name` of `kind` with `value`.
    #[must_use]
    pub fn new(kind: Kind, name: impl Into<String>, value: impl Into<String>) -> Self {
        let (name, value) = (name.into(), value.into());
        Self { kind, name, value }
    }

    /// The kind of the thing named.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The name of the thing named.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value the line gives it.
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }
}

impl Display for NamedLine {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "- {} `{}`: `{}`", self.kind, self.name, self.value)
    }
}
