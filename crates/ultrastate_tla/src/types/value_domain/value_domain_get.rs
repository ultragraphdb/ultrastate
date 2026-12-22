// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::ValueDomain;
use super::value_domain_kind::Kind;

impl ValueDomain {
    /// The value at `index`; `None` from [`ValueDomain::size`] on.
    #[must_use]
    pub fn get(&self, index: u128) -> Option<Value> {
        if index >= self.size {
            return None;
        }
        match &self.kind {
            Kind::List(values) => values.get(usize::try_from(index).ok()?).cloned(),
            Kind::Ints(values) => i32::try_from(values.nth(index)?).ok().map(Value::Int),
            Kind::Subset(elements) => {
                let chosen = elements
                    .iter()
                    .enumerate()
                    .filter(|(bit, _)| index >> bit & 1 == 1);
                Value::set(chosen.map(|(_, element)| element.clone()).collect()).ok()
            }
            Kind::Function { keys, range } => {
                let mut rest = index;
                let mut pairs = Vec::with_capacity(keys.len());
                for key in keys {
                    pairs.push((key.clone(), range.get(rest % range.size)?));
                    rest /= range.size;
                }
                Value::function(pairs).ok()
            }
            Kind::Tuple(parts) => Some(Value::tuple(digits(parts, index)?)),
            Kind::Record(names, parts, sentinel) => match (sentinel, index.checked_sub(1)) {
                (Some(sentinel), None) => Some(sentinel.clone()),
                (Some(_), Some(record)) => Some(Value::record(
                    names.iter().copied().zip(digits(parts, record)?).collect(),
                )),
                (None, _) => Some(Value::record(
                    names.iter().copied().zip(digits(parts, index)?).collect(),
                )),
            },
            Kind::Seq { element, capacity } => seq_at(element, *capacity, index),
            Kind::Union(variants) => {
                let mut rest = index;
                for variant in variants {
                    if rest < variant.size {
                        return variant.get(rest);
                    }
                    rest -= variant.size;
                }
                None
            }
        }
    }
}

/// The sequence at `index` among those of length at most `capacity` over `element`: the lengths
/// in ascending order, each length's sequences as the digits of the rest of the index, the first
/// element varying fastest.
fn seq_at(element: &ValueDomain, capacity: usize, index: u128) -> Option<Value> {
    let mut rest = index;
    let mut block = 1_u128;
    for length in 0..=capacity {
        if rest < block {
            let mut items = Vec::with_capacity(length);
            for _ in 0..length {
                items.push(element.get(rest % element.size)?);
                rest /= element.size;
            }
            return Some(Value::tuple(items));
        }
        rest -= block;
        block = block.checked_mul(element.size)?;
    }
    None
}

/// The values of `parts` at the mixed-radix digits of `index`, the first part varying fastest.
fn digits(parts: &[ValueDomain], index: u128) -> Option<Vec<Value>> {
    let mut rest = index;
    let mut values = Vec::with_capacity(parts.len());
    for part in parts {
        values.push(part.get(rest % part.size.max(1))?);
        rest /= part.size.max(1);
    }
    Some(values)
}
