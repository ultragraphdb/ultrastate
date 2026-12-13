// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Location;

use crate::RustType;

/// A field of a generated struct or union variant: its specification name, its type, and where
/// the specification declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeField {
    name: String,
    ty: RustType,
    location: Location,
}

impl TypeField {
    /// The field `name` of type `ty`, declared at `location`.
    #[must_use]
    pub fn new(name: &str, ty: RustType, location: Location) -> Self {
        Self {
            name: name.to_owned(),
            ty,
            location,
        }
    }

    /// The field's name in the specification.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its type.
    #[must_use]
    pub fn ty(&self) -> &RustType {
        &self.ty
    }

    /// Where the specification declares it.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    pub(crate) fn set_ty(&mut self, ty: RustType) {
        self.ty = ty;
    }
}
