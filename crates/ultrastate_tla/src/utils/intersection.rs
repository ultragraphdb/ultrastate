// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::{EnumType, IntDomain, TlaType};

/// The values both `a` and `b` hold, for integers, strings, booleans and subsets of them, and
/// for two equal types; `None` for other types. An intersection equal to one side keeps that
/// side's name and sentinel.
pub(crate) fn intersection(a: &TlaType, b: &TlaType) -> Option<TlaType> {
    match (a, b) {
        (TlaType::Int(x), TlaType::Int(y)) => {
            let values = common(x.values(), y.values());
            Some(TlaType::Int(
                kept(x, y, &values, IntDomain::values)
                    .map_or_else(|| IntDomain::new(None, values.clone(), None), Clone::clone),
            ))
        }
        (TlaType::Enum(x), TlaType::Enum(y)) => {
            let values = common(x.values(), y.values());
            Some(TlaType::Enum(
                kept(x, y, &values, EnumType::values)
                    .map_or_else(|| EnumType::new(None, values.clone()), Clone::clone),
            ))
        }
        (TlaType::Bool(x), TlaType::Bool(y)) => Some(TlaType::Bool(common(x, y))),
        (TlaType::Subset(x), TlaType::Subset(y)) => {
            Some(TlaType::Subset(Box::new(intersection(x, y)?)))
        }
        _ => (a == b).then(|| a.clone()),
    }
}

/// The values of `x` that `y` also holds, in `x`'s order.
fn common<T: PartialEq + Clone>(x: &[T], y: &[T]) -> Vec<T> {
    x.iter()
        .filter(|value| y.contains(value))
        .cloned()
        .collect()
}

/// `x` or `y`, whichever holds exactly `values`.
fn kept<'t, D, T: PartialEq>(
    x: &'t D,
    y: &'t D,
    values: &[T],
    values_of: impl Fn(&D) -> &[T],
) -> Option<&'t D> {
    [x, y].into_iter().find(|side| values_of(side) == values)
}
