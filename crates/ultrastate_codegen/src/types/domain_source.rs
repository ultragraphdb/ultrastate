// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::Location;

/// Where a domain constant comes from: the definition it is named after, if any, and where the
/// definition or the set stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DomainSource {
    /// The definition the constant is named after; `None` for a set no definition names.
    pub owner: Option<String>,
    /// Where the definition or the set stands.
    pub at: Location,
}

impl DomainSource {
    /// The source in a refusal: `the definition Dom` or `the set at Dom.tla:4`.
    pub(crate) fn describe(&self) -> String {
        match &self.owner {
            Some(owner) => format!("the definition {owner}"),
            None => format!("the set at {}", self.at),
        }
    }
}
