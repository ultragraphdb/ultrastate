// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::fmt;

use crate::{Location, Refusal};

/// A construct outside `TLA-core`, and where it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubsetError {
    refusal: Refusal,
    location: Option<Location>,
}

impl SubsetError {
    /// A refusal at `location`; `None` when the construct is missing rather than written.
    #[must_use]
    pub fn new(refusal: Refusal, location: Option<Location>) -> Self {
        Self { refusal, location }
    }

    /// What was refused.
    #[must_use]
    pub fn refusal(&self) -> &Refusal {
        &self.refusal
    }

    /// Where the refused construct stands.
    #[must_use]
    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }
}

impl fmt::Display for SubsetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.location {
            Some(location) => write!(f, "{location}: {}", self.refusal),
            None => write!(f, "{}", self.refusal),
        }
    }
}

impl std::error::Error for SubsetError {}
