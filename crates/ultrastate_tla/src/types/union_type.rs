// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Variant;

/// A finite union of tagged record sets, as `Event` and `Message`, with one variant per tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnionType {
    name: Option<String>,
    variants: Vec<Variant>,
}

impl UnionType {
    /// The union of `variants`, named by `name` if a definition names it.
    #[must_use]
    pub fn new(name: Option<&str>, variants: Vec<Variant>) -> Self {
        Self {
            name: name.map(str::to_owned),
            variants,
        }
    }

    /// The definition that names the union.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The variants, in the specification's order.
    #[must_use]
    pub fn variants(&self) -> &[Variant] {
        &self.variants
    }

    /// The variant tagged `tag`.
    #[must_use]
    pub fn variant(&self, tag: &str) -> Option<&Variant> {
        self.variants.iter().find(|variant| variant.tag() == tag)
    }
}
