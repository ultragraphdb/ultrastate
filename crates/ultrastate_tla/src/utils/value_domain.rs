// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use crate::utils::admission::Admission;
use crate::{Field, TlaType};

/// The values of a `TLA-core` type, numbered from 0 and built on demand: index `i` is the
/// `i`-th value in a fixed mixed-radix order, so a type of millions of values takes no more
/// memory than its parts.
pub(crate) struct ValueDomain {
    size: u128,
    kind: Kind,
}

enum Kind {
    /// Booleans, integers or strings, listed.
    List(Vec<Value>),
    /// The subsets of the listed elements, as bit patterns of the index.
    Subset(Vec<Value>),
    /// The functions from the listed keys into a range, as digits of the index.
    Function {
        keys: Vec<Value>,
        range: Box<ValueDomain>,
    },
    /// Tuples, one part per component.
    Tuple(Vec<ValueDomain>),
    /// Records, with the sentinel record first if the type declares one.
    Record(Vec<Symbol>, Vec<ValueDomain>, Option<Value>),
    /// Tagged records, variant by variant, each a record whose names include `tag`.
    Union(Vec<ValueDomain>),
}

impl ValueDomain {
    /// The values of `ty`, with the sentinel records `admission` holds.
    ///
    /// # Errors
    /// What is wrong when a type has more than `u128::MAX` values, an integer leaves `i32`,
    /// or a sentinel record has no value.
    pub(crate) fn of(ty: &TlaType, admission: &Admission) -> Result<Self, String> {
        match ty {
            TlaType::Bool(values) => {
                Ok(Self::list(values.iter().map(|b| Value::Bool(*b)).collect()))
            }
            TlaType::Int(domain) => {
                let values = domain.values().iter().map(|n| {
                    i32::try_from(*n)
                        .map(Value::Int)
                        .map_err(|_| format!("{n} leaves i32"))
                });
                Ok(Self::list(values.collect::<Result<_, _>>()?))
            }
            TlaType::Enum(strings) => Ok(Self::list(
                strings.values().iter().map(|s| Value::str(s)).collect(),
            )),
            TlaType::Subset(element) => {
                let elements = Self::of(element, admission)?.all();
                let bits = u32::try_from(elements.len()).map_err(|_| too_many(ty))?;
                let size = 2_u128.checked_pow(bits).ok_or_else(|| too_many(ty))?;
                Ok(Self {
                    size,
                    kind: Kind::Subset(elements),
                })
            }
            TlaType::Function(function) => {
                let keys = Self::of(function.domain(), admission)?.all();
                let range = Self::of(function.range(), admission)?;
                let digits = u32::try_from(keys.len()).map_err(|_| too_many(ty))?;
                let size = range.size.checked_pow(digits).ok_or_else(|| too_many(ty))?;
                Ok(Self {
                    size,
                    kind: Kind::Function {
                        keys,
                        range: Box::new(range),
                    },
                })
            }
            TlaType::Tuple(items) => {
                let parts = items.iter().map(|item| Self::of(item, admission));
                let parts: Vec<Self> = parts.collect::<Result<_, _>>()?;
                let size = product(&parts).ok_or_else(|| too_many(ty))?;
                Ok(Self {
                    size,
                    kind: Kind::Tuple(parts),
                })
            }
            TlaType::Record(record) => {
                let sentinel = record.sentinel().map(|name| {
                    admission
                        .sentinel(name)
                        .cloned()
                        .ok_or_else(|| format!("no value for {name}"))
                });
                Self::record(ty, None, record.fields(), sentinel.transpose()?, admission)
            }
            TlaType::Union(union) => {
                let variants = union.variants().iter().map(|variant| {
                    Self::record(ty, Some(variant.tag()), variant.fields(), None, admission)
                });
                let variants: Vec<Self> = variants.collect::<Result<_, _>>()?;
                let size = variants
                    .iter()
                    .try_fold(0_u128, |sum, v| sum.checked_add(v.size));
                Ok(Self {
                    size: size.ok_or_else(|| too_many(ty))?,
                    kind: Kind::Union(variants),
                })
            }
        }
    }

    /// The records with `fields`, the field `tag` set to `tag` if given, and `sentinel`.
    fn record(
        ty: &TlaType,
        tag: Option<&str>,
        fields: &[Field],
        sentinel: Option<Value>,
        admission: &Admission,
    ) -> Result<Self, String> {
        let mut names: Vec<Symbol> = Vec::new();
        let mut parts: Vec<Self> = Vec::new();
        if let Some(tag) = tag {
            names.push(Symbol::intern("tag"));
            parts.push(Self::list(vec![Value::str(tag)]));
        }
        for field in fields {
            names.push(Symbol::intern(field.name()));
            parts.push(Self::of(field.ty(), admission)?);
        }
        let records = product(&parts).ok_or_else(|| too_many(ty))?;
        let size = records
            .checked_add(u128::from(sentinel.is_some()))
            .ok_or_else(|| too_many(ty))?;
        Ok(Self {
            size,
            kind: Kind::Record(names, parts, sentinel),
        })
    }

    fn list(values: Vec<Value>) -> Self {
        Self {
            size: values.len() as u128,
            kind: Kind::List(values),
        }
    }

    /// The number of values.
    pub(crate) fn size(&self) -> u128 {
        self.size
    }

    /// Every value, in order; for small domains only.
    pub(crate) fn all(&self) -> Vec<Value> {
        (0..self.size).filter_map(|index| self.get(index)).collect()
    }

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

/// The product of the sizes of `parts`; `None` past `u128::MAX`.
fn product(parts: &[ValueDomain]) -> Option<u128> {
    parts
        .iter()
        .try_fold(1_u128, |size, part| size.checked_mul(part.size))
}

fn too_many(ty: &TlaType) -> String {
    format!("{ty:?} has more than 2^128 values")
}
