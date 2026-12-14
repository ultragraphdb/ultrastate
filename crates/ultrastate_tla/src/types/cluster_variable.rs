// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{Location, TlaType};

/// A state variable of a cluster specification, the finite type its type invariant gives it, and
/// where the invariant first types it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterVariable {
    name: String,
    ty: TlaType,
    typed_at: Location,
}

impl ClusterVariable {
    /// The variable `name` of type `ty`, which the conjunct at `typed_at` gives it first.
    #[must_use]
    pub fn new(name: &str, ty: TlaType, typed_at: Location) -> Self {
        Self {
            name: name.to_owned(),
            ty,
            typed_at,
        }
    }

    /// The variable's name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Its type.
    #[must_use]
    pub fn ty(&self) -> &TlaType {
        &self.ty
    }

    /// The conjunct of the type invariant that first types the variable.
    #[must_use]
    pub fn typed_at(&self) -> &Location {
        &self.typed_at
    }
}
