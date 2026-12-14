// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::TlaType;

use super::CheckCrate;
use super::check_crate_structs::CANDIDATES;
use super::check_crate_values::Enumerable;
use crate::{RustType, TypeKind};

/// The most values of a type the check crate enumerates: 2^16.
pub(super) const MOST: u128 = 1 << 16;

/// Why a type of more than [`MOST`] values is not enumerated.
const TOO_MANY: &str = "more than 2^16 values";

/// Why a struct or sequence struct with more than [`CANDIDATES`] candidate values is not
/// enumerated.
const TOO_MANY_CANDIDATES: &str = "more than 2^22 candidate values";

/// Why a type the check crate cannot build values of is not enumerated.
const UNBUILT: &str = "holds a value the check crate cannot build";

impl CheckCrate<'_> {
    /// The number of values of the type `name`: its TLA+ set's when a definition names it,
    /// otherwise what its storage holds. `None` beyond `u128` or for no type.
    pub(super) fn def_size(&self, name: &str) -> Option<u128> {
        if let Some(tla) = self.tla_types.get(name) {
            return tla.cardinality();
        }
        let def = self
            .generated
            .type_defs()
            .iter()
            .find(|d| d.name() == name)?;
        match def.kind() {
            TypeKind::Struct(fields) => product(fields.iter().map(|f| self.rust_size(f.ty()))),
            // Every enum and union is a set a definition names, typed above.
            TypeKind::Enum(_) | TypeKind::Union(_) => None,
            TypeKind::Seq(element, capacity) => sequences(self.rust_size(element)?, *capacity),
            TypeKind::BitSet(_, count) => 2_u128.checked_pow(u32::try_from(*count).ok()?),
        }
    }

    /// The number of values a field of type `ty` holds; `None` beyond `u128` or for a type no
    /// expression fixed. An integer counts every value of its range, a `Set` every subset of
    /// its domain.
    pub(super) fn rust_size(&self, ty: &RustType) -> Option<u128> {
        match ty {
            RustType::Int(range) => u128::try_from(range.hi() - range.lo() + 1).ok(),
            RustType::Bool => Some(2),
            RustType::Enum(name)
            | RustType::Struct(name)
            | RustType::Union(name)
            | RustType::Seq(name, ..)
            | RustType::Subset(name) => self.def_size(name),
            RustType::Bits(domain) => {
                let values = self.generated.domains().get(domain)?.len();
                2_u128.checked_pow(u32::try_from(values).ok()?)
            }
            RustType::Array(len, element) => self
                .rust_size(element)?
                .checked_pow(u32::try_from(*len).ok()?),
            RustType::Opt(element) => self.rust_size(element)?.checked_add(1),
            RustType::Unknown => None,
        }
    }

    /// The number of values of the cluster's state: the product of its variables'.
    pub(super) fn state_size(&self) -> Option<u128> {
        product(
            self.cluster
                .variables()
                .iter()
                .map(|(_, ty, _)| self.rust_size(ty)),
        )
    }

    /// Why the type `name`, which the check crate does not enumerate, is left out.
    pub(super) fn skip_reason(&self, name: &str, enumerable: &Enumerable) -> &'static str {
        let typed = self.generated.type_defs().iter().find(|d| d.name() == name);
        let record = match self.tla_types.get(name) {
            Some(TlaType::Record(record)) => Some(record),
            Some(_) | None => None,
        };
        let candidates = typed.and_then(|def| match def.kind() {
            TypeKind::Struct(fields) => self.combinations(fields, record, enumerable),
            TypeKind::Seq(element, capacity) => self
                .seq_candidates(element, *capacity, enumerable)
                .map(|(_, n)| n),
            TypeKind::Enum(_) | TypeKind::Union(_) | TypeKind::BitSet(..) => None,
        });
        if candidates.is_some_and(|n| n > CANDIDATES)
            && self.def_size(name).is_some_and(|n| n <= MOST)
        {
            return TOO_MANY_CANDIDATES;
        }
        size_reason(self.def_size(name))
    }
}

/// Why a type of `size` values, which the check crate does not enumerate, is left out: too
/// many, or a value it cannot build.
pub(super) fn size_reason(size: Option<u128>) -> &'static str {
    if size.is_none_or(|n| n > MOST) {
        TOO_MANY
    } else {
        UNBUILT
    }
}

/// The product of `sizes`; `None` when one is unknown or the product exceeds `u128`.
fn product(mut sizes: impl Iterator<Item = Option<u128>>) -> Option<u128> {
    sizes.try_fold(1_u128, |total, size| total.checked_mul(size?))
}

/// The sequences of at most `capacity` elements over `elements` values.
pub(super) fn sequences(elements: u128, capacity: usize) -> Option<u128> {
    let mut power = 1_u128;
    let mut sum = 1_u128;
    for _ in 0..capacity {
        power = power.checked_mul(elements)?;
        sum = sum.checked_add(power)?;
    }
    Some(sum)
}
