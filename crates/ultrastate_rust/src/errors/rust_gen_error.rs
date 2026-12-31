// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

/// Error returned when `rust_gen` refuses a configuration, specification, or Rocq invocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustGenError {
    place: Option<String>,
    reason: String,
}

impl RustGenError {
    /// Creates an error without a specific definition name.
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            place: None,
            reason: reason.into(),
        }
    }

    /// Creates an error attributed to `place` (such as a definition name or file path).
    #[must_use]
    pub fn at(place: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            place: Some(place.into()),
            reason: reason.into(),
        }
    }

    /// The definition name or path where the error occurred, if any.
    #[must_use]
    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }

    /// The refusal or failure description.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }
}

impl fmt::Display for RustGenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.place {
            Some(place) => write!(f, "{place}: {}", self.reason),
            None => f.write_str(&self.reason),
        }
    }
}

impl std::error::Error for RustGenError {}
