// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{Location, TlaType};

/// A field of a record type, with its type and where the specification declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    name: String,
    ty: TlaType,
    location: Location,
}

impl Field {
    /// The field `name` of type `ty`, declared at `location`.
    #[must_use]
    pub fn new(name: &str, ty: TlaType, location: Location) -> Self {
        Self {
            name: name.to_owned(),
            ty,
            location,
        }
    }

    /// The field's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its type.
    #[must_use]
    pub fn ty(&self) -> &TlaType {
        &self.ty
    }

    /// Where the specification declares it.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }
}
