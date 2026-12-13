// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Location;

/// An arm of `Step`'s `CASE`: the tag it tests `e.tag` against, where it stands, the fields
/// of `s` it reads, and the operators it calls with `s` alone, which the check may abstract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepArm {
    tag: String,
    location: Location,
    reads: Vec<String>,
    operators: Vec<String>,
}

impl StepArm {
    /// The arm for `tag` at `location`, reading the fields `reads` and calling `operators`.
    #[must_use]
    pub fn new(tag: &str, location: Location, reads: Vec<String>, operators: Vec<String>) -> Self {
        Self {
            tag: tag.to_owned(),
            location,
            reads,
            operators,
        }
    }

    /// The tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Where the arm's guard stands.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }

    /// The fields of `s` the arm reads, in `Node`'s order; every field when it reads `s` whole.
    #[must_use]
    pub fn reads(&self) -> &[String] {
        &self.reads
    }

    /// The operators the arm calls with `s` alone whose bodies read fields of `s`, in the
    /// order first called.
    #[must_use]
    pub fn operators(&self) -> &[String] {
        &self.operators
    }
}
