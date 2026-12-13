// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{Field, Location};

/// One tag of a union of tagged records, with the fields other than `tag`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variant {
    tag: String,
    fields: Vec<Field>,
    location: Location,
}

impl Variant {
    /// The records tagged `tag` with `fields`, declared at `location`.
    #[must_use]
    pub fn new(tag: &str, fields: Vec<Field>, location: Location) -> Self {
        Self {
            tag: tag.to_owned(),
            fields,
            location,
        }
    }

    /// The tag.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The fields other than `tag`, in the specification's order.
    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// Where the specification declares the tag.
    #[must_use]
    pub fn location(&self) -> &Location {
        &self.location
    }
}
