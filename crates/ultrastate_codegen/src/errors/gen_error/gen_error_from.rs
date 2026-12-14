// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{LoadError, ObligationError, SubsetError};

use crate::GenError;

impl From<LoadError> for GenError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

impl From<SubsetError> for GenError {
    fn from(error: SubsetError) -> Self {
        Self::Subset(error)
    }
}

impl From<ObligationError> for GenError {
    fn from(error: ObligationError) -> Self {
        Self::Obligations(error)
    }
}
