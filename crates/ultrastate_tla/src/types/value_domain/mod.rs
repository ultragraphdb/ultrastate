// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod value_domain_get;
mod value_domain_kind;
mod value_domain_other;

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use crate::types::admission::Admission;
use crate::{Field, FunctionType, SeqType, TlaModel, TlaType};
use value_domain_kind::Kind;

/// The most keys a function type, or elements a subset type, may list: the keys and elements
/// are held in memory.
const MAX_LISTED: u128 = 1 << 16;

/// The values of a `TLA-core` type, numbered from 0 and built on demand: index `i` is the
/// `i`-th value in a fixed mixed-radix order, so a type of millions of values takes no more
/// memory than its parts.
pub struct ValueDomain {
    size: u128,
    kind: Kind,
}

impl ValueDomain {
    /// The values of `ty`, a type of `model`.
    ///
    /// # Errors
    /// What is wrong when a type has more than `u128::MAX` values, a function type more than
    /// 65,536 keys, an integer leaves `i32`, or a sentinel record does not evaluate.
    pub fn new(model: &TlaModel, ty: &TlaType) -> Result<Self, String> {
        Self::of(ty, &Admission::new(model, &[ty])?)
    }

    /// The values of `ty`, with the sentinel records `admission` holds. Sizes are checked
    /// before any keys or elements are listed.
    ///
    /// # Errors
    /// What is wrong when a type has more than `u128::MAX` values, a function type more than
    /// [`MAX_LISTED`] keys, an integer leaves `i32`, or a sentinel record has no value.
    pub(crate) fn of(ty: &TlaType, admission: &Admission) -> Result<Self, String> {
        match ty {
            TlaType::Bool(values) => {
                Ok(Self::list(values.iter().map(|b| Value::Bool(*b)).collect()))
            }
            TlaType::Int(domain) => {
                let values = domain.values().clone();
                let bounds = values.runs().iter().flat_map(|(lo, hi)| [*lo, *hi]);
                if let Some(n) = bounds.into_iter().find(|n| i32::try_from(*n).is_err()) {
                    return Err(format!("{n} leaves i32"));
                }
                Ok(Self {
                    size: values.count(),
                    kind: Kind::Ints(values),
                })
            }
            TlaType::Enum(strings) => Ok(Self::list(
                strings.values().iter().map(|s| Value::str(s)).collect(),
            )),
            TlaType::Subset(element) => Self::subset(ty, element, admission),
            TlaType::Function(function) => Self::function(ty, function, admission),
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
            TlaType::Seq(seq) => Self::seq(ty, seq, admission),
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

    /// The subsets of `element`'s values, `ty` being their type.
    fn subset(ty: &TlaType, element: &TlaType, admission: &Admission) -> Result<Self, String> {
        let elements = Self::of(element, admission)?;
        if elements.size >= u128::BITS.into() {
            return Err(too_many(ty));
        }
        let size = 1_u128 << elements.size;
        Ok(Self {
            size,
            kind: Kind::Subset(elements.all()),
        })
    }

    /// The functions of `function`, `ty` being their type.
    fn function(
        ty: &TlaType,
        function: &FunctionType,
        admission: &Admission,
    ) -> Result<Self, String> {
        let keys = Self::of(function.domain(), admission)?;
        if keys.size > MAX_LISTED {
            return Err(format!("{ty:?} has more than {MAX_LISTED} keys"));
        }
        let range = Self::of(function.range(), admission)?;
        let digits = u32::try_from(keys.size).map_err(|_| too_many(ty))?;
        let size = range.size.checked_pow(digits).ok_or_else(|| too_many(ty))?;
        Ok(Self {
            size,
            kind: Kind::Function {
                keys: keys.all(),
                range: Box::new(range),
            },
        })
    }

    /// The sequences of `seq`, `ty` being their type: `|S|^0 + |S|^1 + ... + |S|^n` values.
    fn seq(ty: &TlaType, seq: &SeqType, admission: &Admission) -> Result<Self, String> {
        let element = Self::of(seq.element(), admission)?;
        let size = ty.cardinality().ok_or_else(|| too_many(ty))?;
        Ok(Self {
            size,
            kind: Kind::Seq {
                element: Box::new(element),
                capacity: seq.capacity(),
            },
        })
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
    #[must_use]
    pub fn size(&self) -> u128 {
        self.size
    }

    /// Every value, in order; for domains of at most [`MAX_LISTED`] values only.
    fn all(&self) -> Vec<Value> {
        (0..self.size).filter_map(|index| self.get(index)).collect()
    }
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
