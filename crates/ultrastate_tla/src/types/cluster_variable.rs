// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::TlaType;

/// A state variable of a cluster specification and the finite type its type invariant gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClusterVariable {
    name: String,
    ty: TlaType,
}

impl ClusterVariable {
    /// The variable `name` of type `ty`.
    #[must_use]
    pub fn new(name: &str, ty: TlaType) -> Self {
        Self {
            name: name.to_owned(),
            ty,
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
}
