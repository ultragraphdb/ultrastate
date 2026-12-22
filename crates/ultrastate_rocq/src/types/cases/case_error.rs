// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::OracleError;

use crate::RocqError;

/// Why a case has no expected value.
#[derive(Debug)]
pub(super) enum CaseError {
    /// `tla-rs` finds no value, as TLA+ leaves it open: its message.
    Undefined(String),
    /// Anything else.
    Refused(RocqError),
}

impl From<RocqError> for CaseError {
    fn from(error: RocqError) -> Self {
        Self::Refused(error)
    }
}

impl From<OracleError> for CaseError {
    fn from(error: OracleError) -> Self {
        if matches!(error, OracleError::Evaluation { .. }) {
            Self::Undefined(error.to_string())
        } else {
            Self::Refused(error.into())
        }
    }
}

impl From<CaseError> for RocqError {
    fn from(error: CaseError) -> Self {
        match error {
            CaseError::Undefined(what) => Self::new(&what, None),
            CaseError::Refused(error) => error,
        }
    }
}

/// `result`, or `None` where `tla-rs` finds no value.
pub(super) fn defined<T>(result: Result<T, CaseError>) -> Result<Option<T>, RocqError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(CaseError::Undefined(_)) => Ok(None),
        Err(CaseError::Refused(error)) => Err(error),
    }
}
