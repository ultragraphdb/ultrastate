// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{LoadError, OracleError, SubsetError};

use super::RocqError;

impl From<LoadError> for RocqError {
    fn from(error: LoadError) -> Self {
        Self::new(&error.to_string(), None)
    }
}

impl From<OracleError> for RocqError {
    fn from(error: OracleError) -> Self {
        Self::new(&error.to_string(), None)
    }
}

impl From<SubsetError> for RocqError {
    fn from(error: SubsetError) -> Self {
        Self::new(&error.refusal().to_string(), error.location().cloned())
    }
}
