// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The dense index of a value of a `TLA-core` type, and its inverse, as generated code: an
//! integer by its offset, a Boolean as 0 and 1, an enumeration by its string's position, a set
//! over `k` values as its `k`-bit mask, a function `[D -> T]` as `|D|` digits of base `|T|`
//! (the first the highest), a sequence `BSeq(S, n)` by its length's offset and then base
//! `|S|`, and a record by mixed radix over its fields, the last the lowest digit, with its
//! sentinel record last.

use ultrastate_tla::{RecordType, TlaType};

use super::type_table_dense_code::{
    count_of, digit_code, equals, fold, int_index, int_value, scaled, set_values, too_many,
};
use crate::utils::code::paren;
use crate::utils::names::{snake, variant_name};
use crate::{GenError, RustType, TypeKind, TypeTable};

/// A digit of a mixed-radix number: the number as `usize` code, the digit's radix and its
/// number of values. The digit is `r / radix % count`.
pub(super) type Digit<'d> = (&'d str, i64, i64);

impl TypeTable {
    /// The `i32` code of the position of `x` among the values of `tla`, stored as `rust`; `x` is
    /// code of the value as expressions compute it. The code applies `?` to an `Option`, which
    /// gives `None` for a value outside `tla`, where it cannot tell otherwise. `depth` numbers
    /// the bindings of nested closures.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] for a union or a bitset struct, which a field cannot index
    /// here; [`GenError::Range`] for a type of more values than `i64` counts.
    pub(super) fn dense_index(
        &self,
        (rust, tla): (&RustType, &TlaType),
        x: &str,
        depth: usize,
    ) -> Result<String, GenError> {
        match (rust, tla) {
            (RustType::Int(_), TlaType::Int(domain)) => Ok(int_index(domain, x)),
            (RustType::Bool, TlaType::Bool(values)) => Ok(match values.as_slice() {
                [true] => format!("{}.then_some(0)?", paren(x)),
                [false] => format!("(!{}).then_some(0)?", paren(x)),
                _ => format!("i32::from({x})"),
            }),
            (RustType::Enum(name), TlaType::Enum(_)) => {
                let arms: Vec<String> = (self.enum_values(name)?.iter().enumerate())
                    .map(|(i, v)| format!("{name}::{} => {i}", variant_name(v)))
                    .collect();
                Ok(format!("match {x} {{ {} }}", arms.join(", ")))
            }
            (RustType::Bits(_), TlaType::Subset(element)) => {
                Ok(format!("set_index({x}, &{})?", set_values(element)?))
            }
            (RustType::Array(_, item), TlaType::Function(function)) => {
                let (acc, it) = (format!("acc{depth}"), format!("item{depth}"));
                let inner =
                    self.dense_index((item, function.range()), &item.load(&it), depth + 1)?;
                let count = count_of(function.range())?;
                let step = format!("{} + {}", scaled(&acc, count), paren(&inner));
                Ok(fold(
                    &format!("{x}.iter()"),
                    (&acc, &format!("&{it}")),
                    &step,
                ))
            }
            (RustType::Seq(_, _, item), TlaType::Seq(seq)) => {
                let (acc, it) = (format!("acc{depth}"), format!("item{depth}"));
                let inner = self.dense_index((item, seq.element()), &it, depth + 1)?;
                let count = count_of(seq.element())?;
                let step = format!("{} + {} + 1", scaled(&acc, count), paren(&inner));
                Ok(fold(&format!("{x}.iter()"), (&acc, &it), &step))
            }
            (RustType::Struct(name), TlaType::Record(record)) => {
                self.record_index(name, record, x, depth)
            }
            _ => Err(GenError::unsupported(
                format!(
                    "an index over a value of {rust:?}, which holds a union or a set of other than integers"
                ),
                None,
            )),
        }
    }

    /// The storage code of the value of `tla`, stored as `rust`, whose position is the digit
    /// `digit`. Code that builds a sequence applies `?` to `try_from_items`, which holds for
    /// every position. `depth` numbers the bindings of nested blocks.
    ///
    /// # Errors
    /// As [`TypeTable::dense_index`].
    pub(super) fn dense_value(
        &self,
        (rust, tla): (&RustType, &TlaType),
        (r, radix, count): Digit<'_>,
        depth: usize,
    ) -> Result<String, GenError> {
        match (rust, tla) {
            (RustType::Int(_), TlaType::Int(domain)) => Ok(int_value(domain, r, radix)),
            (RustType::Bool, TlaType::Bool(values)) => Ok(match values.as_slice() {
                [only] => only.to_string(),
                _ => format!("{} == 1", digit_code(r, radix, 2)),
            }),
            (RustType::Enum(name), TlaType::Enum(_)) => {
                let variant = |v: &String| format!("{name}::{}", variant_name(v));
                match self.enum_values(name)? {
                    [init @ .., last] if !init.is_empty() => {
                        let mut arms: Vec<String> = (init.iter().enumerate())
                            .map(|(i, v)| format!("{i} => {}", variant(v)))
                            .collect();
                        arms.push(format!("_ => {}", variant(last)));
                        let d = digit_code(r, radix, count);
                        Ok(format!("match {d} {{ {} }}", arms.join(", ")))
                    }
                    [only] => Ok(variant(only)),
                    _ => Err(GenError::Internal(format!(
                        "the enum {name} without values"
                    ))),
                }
            }
            (RustType::Bits(_), TlaType::Subset(element)) => {
                Ok(format!("set_at({r}, {radix}, &{})", set_values(element)?))
            }
            (RustType::Array(len, item), TlaType::Function(function)) => {
                let base = count_of(function.range())?;
                let mut items = Vec::new();
                let mut scale = radix;
                for _ in 0..*len {
                    items.push(self.dense_value(
                        (item, function.range()),
                        (r, scale, base),
                        depth,
                    )?);
                    scale = scale
                        .checked_mul(base)
                        .ok_or_else(|| too_many("a function"))?;
                }
                items.reverse();
                Ok(format!("[{}]", items.join(", ")))
            }
            (RustType::Seq(name, capacity, item), TlaType::Seq(seq)) => self.seq_value(
                (name, *capacity, item),
                seq.element(),
                (r, radix, count),
                depth,
            ),
            (RustType::Struct(name), TlaType::Record(record)) => {
                self.record_value(name, record, (r, radix, count), depth)
            }
            _ => Err(GenError::unsupported(
                format!(
                    "an index over a value of {rust:?}, which holds a union or a set of other than integers"
                ),
                None,
            )),
        }
    }

    /// The position of the record `x` of the struct `name` of `record`: mixed radix over its
    /// fields, read through their getters, and the sentinel record after every other.
    fn record_index(
        &self,
        name: &str,
        record: &RecordType,
        x: &str,
        depth: usize,
    ) -> Result<String, GenError> {
        let fields = self.struct_fields(name)?;
        let mut terms = Vec::new();
        let mut radix: i64 = 1;
        for field in record.fields().iter().rev() {
            let rust = (fields.iter().find(|f| f.name() == field.name()))
                .ok_or_else(|| GenError::Internal(format!("no field {} of {name}", field.name())))?
                .ty();
            let getter = format!("{}.{}()", paren(x), snake(field.name()));
            let code = self.dense_index((rust, field.ty()), &getter, depth)?;
            terms.push(scaled(&code, radix));
            radix = radix
                .checked_mul(count_of(field.ty())?)
                .ok_or_else(|| too_many("a record"))?;
        }
        terms.reverse();
        let sum = if terms.is_empty() {
            "0".to_owned()
        } else {
            terms.join(" + ")
        };
        match self.sentinel_fields(name) {
            Some(literals) => {
                let same: Vec<String> = (record.fields().iter().zip(&literals))
                    .map(|(field, value)| {
                        equals(&format!("{}.{}()", paren(x), snake(field.name())), value)
                    })
                    .collect();
                Ok(format!(
                    "if {} {{ {radix} }} else {{ {sum} }}",
                    same.join(" && ")
                ))
            }
            None => Ok(sum),
        }
    }

    /// The record of the struct `name` of `record` at the digit `digit`.
    fn record_value(
        &self,
        name: &str,
        record: &RecordType,
        (r, radix, count): Digit<'_>,
        depth: usize,
    ) -> Result<String, GenError> {
        let sentinel = self.sentinel_fields(name);
        let d = format!("d{depth}");
        let (number, base) = if sentinel.is_some() {
            (d.as_str(), 1)
        } else {
            (r, radix)
        };
        let mut inits = Vec::new();
        let mut scale = base;
        for field in record.fields().iter().rev() {
            let rust = (self
                .struct_fields(name)?
                .iter()
                .find(|f| f.name() == field.name()))
            .ok_or_else(|| GenError::Internal(format!("no field {} of {name}", field.name())))?
            .ty()
            .clone();
            let n = count_of(field.ty())?;
            let value = self.dense_value((&rust, field.ty()), (number, scale, n), depth + 1)?;
            inits.push(format!("{}: {value}", snake(field.name())));
            scale = scale.checked_mul(n).ok_or_else(|| too_many("a record"))?;
        }
        inits.reverse();
        let built = format!("{name} {{ {} }}", inits.join(", "));
        Ok(match sentinel {
            Some(literals) => {
                let fields: Vec<String> = (record.fields().iter().zip(&literals))
                    .map(|(field, value)| format!("{}: {value}", snake(field.name())))
                    .collect();
                let product = count.saturating_sub(1);
                format!(
                    "{{ let {d} = {}; if {d} == {product} {{ {name} {{ {} }} }} else {{ {built} }} }}",
                    digit_code(r, radix, count),
                    fields.join(", ")
                )
            }
            None => built,
        })
    }

    /// The sequence of the struct `name` of `capacity` items of `item`, the values of `element`,
    /// at the digit `digit`: by its length, the first of each length after every shorter one,
    /// and then by its items in base `|element|`.
    fn seq_value(
        &self,
        (name, capacity, item): (&str, usize, &RustType),
        element: &TlaType,
        (r, radix, count): Digit<'_>,
        depth: usize,
    ) -> Result<String, GenError> {
        let base = count_of(element)?;
        let d = format!("d{depth}");
        let (mut arms, mut offset, mut block) = (Vec::new(), 0_i64, 1_i64);
        for len in 0..=capacity {
            let number = if offset == 0 {
                d.clone()
            } else {
                format!("{d} - {offset}")
            };
            let mut items = Vec::new();
            let mut scale = 1_i64;
            for _ in 0..len {
                let value = self.dense_value((item, element), (&number, scale, base), depth + 1)?;
                items.push(item.load(&value));
                scale = scale
                    .checked_mul(base)
                    .ok_or_else(|| too_many("a sequence"))?;
            }
            items.reverse();
            let pattern = match (len == capacity, block) {
                (true, _) => "_".to_owned(),
                (false, 1) => offset.to_string(),
                (false, _) => format!("{offset}..={}", offset + block - 1),
            };
            arms.push(format!(
                "{pattern} => {name}::try_from_items([{}])?",
                items.join(", ")
            ));
            offset = offset
                .checked_add(block)
                .ok_or_else(|| too_many("a sequence"))?;
            block = block
                .checked_mul(base)
                .ok_or_else(|| too_many("a sequence"))?;
        }
        Ok(format!(
            "{{ let {d} = {}; match {d} {{ {} }} }}",
            digit_code(r, radix, count),
            arms.join(", ")
        ))
    }

    /// The strings of the enum `name`, in its variants' order.
    fn enum_values(&self, name: &str) -> Result<&[String], GenError> {
        match self
            .defs
            .iter()
            .find(|def| def.name() == name)
            .map(|def| def.kind())
        {
            Some(TypeKind::Enum(values)) => Ok(values),
            _ => Err(GenError::Internal(format!("no enum {name}"))),
        }
    }

    /// The sentinel record of the struct `name` as Rust literals, one per field, if it declares
    /// one.
    fn sentinel_fields(&self, name: &str) -> Option<Vec<String>> {
        self.records
            .get(name)
            .and_then(|(_, sentinel)| sentinel.as_ref())
            .map(|(_, literals)| literals.clone())
    }
}
