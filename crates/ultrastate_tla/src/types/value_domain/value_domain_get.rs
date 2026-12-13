// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;

use super::ValueDomain;
use super::value_domain_kind::Kind;

impl ValueDomain {
    /// The value at `index`; `None` from [`ValueDomain::size`] on.
    pub(crate) fn get(&self, index: u128) -> Option<Value> {
        if index >= self.size {
            return None;
        }
        match &self.kind {
            Kind::List(values) => values.get(usize::try_from(index).ok()?).cloned(),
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
