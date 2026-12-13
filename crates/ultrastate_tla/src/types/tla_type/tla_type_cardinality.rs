// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{RecordType, SeqType, TlaType};

impl TlaType {
    /// The number of values of the type; `None` if it exceeds `u128`.
    #[must_use]
    pub fn cardinality(&self) -> Option<u128> {
        match self {
            Self::Bool(values) => u128::try_from(values.len()).ok(),
            Self::Int(domain) => u128::try_from(domain.values().len()).ok(),
            Self::Enum(strings) => u128::try_from(strings.values().len()).ok(),
            Self::Subset(element) => {
                let bits = u32::try_from(element.cardinality()?).ok()?;
                2_u128.checked_pow(bits)
            }
            Self::Function(function) => {
                let exponent = u32::try_from(function.domain().cardinality()?).ok()?;
                function.range().cardinality()?.checked_pow(exponent)
            }
            Self::Tuple(items) => product(items.iter()),
            Self::Record(record) => record_cardinality(record),
            Self::Union(union) => union.variants().iter().try_fold(0_u128, |sum, variant| {
                sum.checked_add(product(variant.fields().iter().map(crate::Field::ty))?)
            }),
            Self::Seq(seq) => seq_cardinality(seq),
        }
    }
}

/// The records of `record`'s fields, and its sentinel record if it declares one.
fn record_cardinality(record: &RecordType) -> Option<u128> {
    let records = product(record.fields().iter().map(crate::Field::ty))?;
    records.checked_add(u128::from(record.sentinel().is_some()))
}

/// The sequences of `seq`: `|S|^0 + |S|^1 + ... + |S|^n`.
fn seq_cardinality(seq: &SeqType) -> Option<u128> {
    let elements = seq.element().cardinality()?;
    match elements {
        // Only the empty sequence.
        0 => return Some(1),
        // One sequence of each length.
        1 => return u128::try_from(seq.capacity()).ok()?.checked_add(1),
        _ => {}
    }
    let mut power = 1_u128;
    let mut sum = 1_u128;
    for _ in 0..seq.capacity() {
        power = power.checked_mul(elements)?;
        sum = sum.checked_add(power)?;
    }
    Some(sum)
}

/// The size of the Cartesian product of `types`.
fn product<'t>(mut types: impl Iterator<Item = &'t TlaType>) -> Option<u128> {
    types.try_fold(1_u128, |size, ty| size.checked_mul(ty.cardinality()?))
}
