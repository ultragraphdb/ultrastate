// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{RustType, TypeTable, TypeVariant};

/// The most scalar values the items of a sequence struct hold. A value of the node is `Copy`
/// and passed by value, so its size bounds every step's copies; the length is then a `u16`.
pub(super) const MAX_SCALARS: u128 = 65_535;

impl TypeTable {
    /// The scalar values a value of `ty` stores: one per integer, Boolean, set and enumeration
    /// value, through the fields of records, the entries of arrays and the slots of sequences;
    /// a union stores its tag and its largest variant, a sequence its length and its items.
    pub(super) fn scalars(&self, ty: &RustType) -> u128 {
        match ty {
            RustType::Int(_)
            | RustType::Bool
            | RustType::Bits(_)
            | RustType::Subset(_)
            | RustType::Enum(_) => 1,
            RustType::Array(len, element) => self.scalars(element).saturating_mul(wide(*len)),
            RustType::Seq(_, capacity, element) => self
                .scalars(element)
                .saturating_mul(wide(*capacity))
                .saturating_add(1),
            RustType::Opt(element) => self.scalars(element).saturating_add(1),
            RustType::Struct(name) => self
                .struct_fields(name)
                .unwrap_or_default()
                .iter()
                .fold(0, |sum, field| sum.saturating_add(self.scalars(field.ty()))),
            RustType::Union(name) => {
                let variants = self.union_variants(name).unwrap_or_default();
                let largest = variants.iter().map(|v| self.variant_scalars(v)).max();
                largest.unwrap_or(0).saturating_add(1)
            }
            RustType::Unknown => 0,
        }
    }

    /// The scalar values the fields of `variant` store.
    fn variant_scalars(&self, variant: &TypeVariant) -> u128 {
        variant
            .fields()
            .iter()
            .fold(0, |sum, field| sum.saturating_add(self.scalars(field.ty())))
    }
}

/// The stem of the name of a sequence struct of `element`s: `Int`, `Bool`, `Set`, the type's
/// name, or `IntArray2` for an array of two integers; `None` for an `Option` or an unknown type.
pub(super) fn stem(element: &RustType) -> Option<String> {
    match element {
        RustType::Int(_) => Some("Int".to_owned()),
        RustType::Bool => Some("Bool".to_owned()),
        RustType::Bits(_) => Some("Set".to_owned()),
        RustType::Enum(name)
        | RustType::Struct(name)
        | RustType::Union(name)
        | RustType::Seq(name, _, _)
        | RustType::Subset(name) => Some(name.clone()),
        RustType::Array(len, element) => Some(format!("{}Array{len}", stem(element)?)),
        RustType::Opt(_) | RustType::Unknown => None,
    }
}

/// `n` as a `u128`.
pub(super) fn wide(n: usize) -> u128 {
    u128::try_from(n).unwrap_or(u128::MAX)
}
