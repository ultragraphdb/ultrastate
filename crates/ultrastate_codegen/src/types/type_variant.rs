// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::TypeField;

/// A variant of a generated union: its tag and its fields other than `tag`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeVariant {
    tag: String,
    fields: Vec<TypeField>,
}

impl TypeVariant {
    /// The variant tagged `tag` with `fields`.
    #[must_use]
    pub fn new(tag: &str, fields: Vec<TypeField>) -> Self {
        Self {
            tag: tag.to_owned(),
            fields,
        }
    }

    /// The tag, which names the variant.
    #[must_use]
    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// The fields, in the specification's order.
    #[must_use]
    pub fn fields(&self) -> &[TypeField] {
        &self.fields
    }
}
