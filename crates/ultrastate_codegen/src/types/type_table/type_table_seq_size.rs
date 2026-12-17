// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{RustType, TypeField, TypeKind, TypeTable, TypeVariant};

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
            | RustType::Subset(..)
            | RustType::Enum(_) => 1,
            RustType::Array(len, element) => self.scalars(element).saturating_mul(wide(*len)),
            RustType::Seq(_, capacity, element) => self
                .scalars(element)
                .saturating_mul(wide(*capacity))
                .saturating_add(1),
            RustType::Opt(element) => self.scalars(element).saturating_add(1),
            RustType::Struct(name, _) => self
                .struct_fields(name)
                .unwrap_or_default()
                .iter()
                .fold(0, |sum, field| sum.saturating_add(self.scalars(field.ty()))),
            RustType::Union(name, _) => {
                let variants = self.union_variants(name).unwrap_or_default();
                let largest = variants.iter().map(|v| self.variant_scalars(v)).max();
                largest.unwrap_or(0).saturating_add(1)
            }
            RustType::Unknown => 0,
        }
    }

    /// Whether a `Node` may fit in eight bytes. Such a node has at most eight scalars, so at most
    /// 64 bytes.
    pub(crate) fn node_may_be_small(&self) -> bool {
        self.struct_fields("Node")
            .is_ok_and(|fields| self.fields_bounds(fields).0 <= 8)
    }

    /// Bounds on the bytes a value of `ty` takes: at least one per scalar but a bitset struct's
    /// words, and at most eight per scalar, padding included, or eight per word.
    pub(super) fn byte_bounds(&self, ty: &RustType) -> (u128, u128) {
        match ty {
            RustType::Int(_) | RustType::Bool | RustType::Bits(_) | RustType::Enum(_) => (1, 8),
            RustType::Subset(name, _) => {
                let count =
                    self.defs
                        .iter()
                        .find(|def| def.name() == name)
                        .and_then(|def| match def.kind() {
                            TypeKind::BitSet(_, count) => Some(*count),
                            TypeKind::Struct(_)
                            | TypeKind::Enum(_)
                            | TypeKind::Union(_)
                            | TypeKind::Seq(..) => None,
                        });
                // Words of `u8` to `u64` hold the bits.
                let bytes = wide(count.unwrap_or(1).div_ceil(8).max(1));
                (bytes, bytes.saturating_mul(8))
            }
            RustType::Array(len, element) => {
                let (lo, hi) = self.byte_bounds(element);
                (lo.saturating_mul(wide(*len)), hi.saturating_mul(wide(*len)))
            }
            RustType::Seq(_, capacity, element) => {
                let (lo, hi) = self.byte_bounds(element);
                let n = wide(*capacity);
                (
                    lo.saturating_mul(n).saturating_add(1),
                    hi.saturating_mul(n).saturating_add(8),
                )
            }
            RustType::Opt(element) => {
                let (lo, hi) = self.byte_bounds(element);
                (lo, hi.saturating_add(8))
            }
            RustType::Struct(name, _) => {
                self.fields_bounds(self.struct_fields(name).unwrap_or_default())
            }
            RustType::Union(name, _) => {
                let variants = self.union_variants(name).unwrap_or_default();
                variants.iter().fold((1, 8), |(lo, hi), v| {
                    let (l, h) = self.fields_bounds(v.fields());
                    (lo.max(l), hi.max(h.saturating_add(8)))
                })
            }
            RustType::Unknown => (0, 0),
        }
    }

    /// The bytes the values of `fields` take together, as [`TypeTable::byte_bounds`] bounds them.
    fn fields_bounds(&self, fields: &[TypeField]) -> (u128, u128) {
        fields.iter().fold((0, 0), |(lo, hi), field| {
            let (l, h) = self.byte_bounds(field.ty());
            (lo.saturating_add(l), hi.saturating_add(h))
        })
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
        | RustType::Struct(name, _)
        | RustType::Union(name, _)
        | RustType::Seq(name, _, _)
        | RustType::Subset(name, _) => Some(name.clone()),
        RustType::Array(len, element) => Some(format!("{}Array{len}", stem(element)?)),
        RustType::Opt(_) | RustType::Unknown => None,
    }
}

/// `n` as a `u128`.
pub(super) fn wide(n: usize) -> u128 {
    u128::try_from(n).unwrap_or(u128::MAX)
}
