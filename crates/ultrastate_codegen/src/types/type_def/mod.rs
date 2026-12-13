// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Location;

use crate::TypeKind;

/// A type the generated crate defines: its name, what it is, and where the specification
/// defines it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDef {
    name: String,
    kind: TypeKind,
    location: Location,
}

impl TypeDef {
    /// The type `name` of `kind`, defined at `location`.
    #[must_use]
    pub fn new(name: &str, kind: TypeKind, location: Location) -> Self {
        Self {
            name: name.to_owned(),
            kind,
            location,
        }
    }

    /// The type's name, the definition's.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// What the type is.
    #[must_use]
    pub fn kind(&self) -> &TypeKind {
        &self.kind
    }

    /// Where the specification defines it.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    pub(crate) fn kind_mut(&mut self) -> &mut TypeKind {
        &mut self.kind
    }
}
