// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod rocq_error_display;
mod rocq_error_from;

use ultrastate_tla::Location;

/// Why nothing was generated: what cannot be used, and where it stands if it stands in a module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RocqError {
    what: String,
    location: Option<Location>,
}

impl RocqError {
    /// The refusal of `what`, which stands at `location`.
    #[must_use]
    pub fn new(what: &str, location: Option<Location>) -> Self {
        Self {
            what: what.to_owned(),
            location,
        }
    }

    /// What cannot be used.
    #[must_use]
    pub fn what(&self) -> &str {
        &self.what
    }

    /// Where it stands.
    #[must_use]
    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }
}

impl std::error::Error for RocqError {}
