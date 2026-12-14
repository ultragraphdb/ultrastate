// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_value::{Symbol, Value};

use crate::utils::code::variant;
use crate::utils::names::{cite, snake, upper, variant_name};
use crate::{GenError, Printer, RustType, TypeVariant};

/// The values of the set definition `name`, of the union `of`, as a Rust array in Rust's order
/// of the values (variant, then fields), not `tla-rs`'s: `tla-rs` orders strings by when they
/// were interned, which depends on the modules a run loaded.
pub(super) fn values_const(
    printer: &Printer<'_>,
    name: &str,
    of: &str,
) -> Result<String, GenError> {
    let model = printer.model();
    let def = model
        .module()
        .definition(name)
        .ok_or_else(|| GenError::unsupported(format!("the missing definition {name}"), None))?;
    let elements = elements(printer, name)?;
    let variants = printer.table().union_variants(of)?;
    let mut keyed = Vec::new();
    for value in elements.iter() {
        keyed.push((key(value, variants)?, value));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let ty = RustType::Union(of.to_owned());
    let mut items = Vec::new();
    for (_, value) in &keyed {
        items.push(format!("    {},", lit(printer, value, &ty)?));
    }
    Ok(format!(
        "/// The values of `{name}` ({}).\npub const {}: [{of}; {}] = [\n{}\n];\n",
        cite(&model.module().definition_location(def)),
        upper(name),
        items.len(),
        items.join("\n")
    ))
}

/// The number of values of the set definition `name`.
pub(super) fn count(printer: &Printer<'_>, name: &str) -> Result<usize, GenError> {
    Ok(elements(printer, name)?.len())
}

/// The elements of the set definition `name`.
fn elements(printer: &Printer<'_>, name: &str) -> Result<std::sync::Arc<[Value]>, GenError> {
    let model = printer.model();
    let def = model
        .module()
        .definition(name)
        .ok_or_else(|| GenError::unsupported(format!("the missing definition {name}"), None))?;
    let failed = |message: String| GenError::Evaluation {
        what: name.to_owned(),
        message,
    };
    let value = model.eval_definition(def).map_err(failed)?;
    value.elements().map_err(|error| failed(error.0))
}

/// The tag of the tagged record `value`.
fn tag_of(value: &Value) -> Result<String, GenError> {
    match value.field(Symbol::intern("tag")) {
        Ok(Value::Str(tag)) => Ok(tag.as_str().to_owned()),
        Ok(_) | Err(_) => Err(GenError::Internal(format!(
            "{value} is not a tagged record"
        ))),
    }
}

/// The field `name` of the record `value`.
fn field_of(value: &Value, name: &str) -> Result<Value, GenError> {
    value
        .field(Symbol::intern(name))
        .map_err(|error| GenError::Internal(error.0))
}

/// The ordering key of the tagged record `value` of `variants`: the variant's position, then
/// each field as a number.
fn key(value: &Value, variants: &[TypeVariant]) -> Result<Vec<i64>, GenError> {
    let tag = tag_of(value)?;
    let (position, variant) = variants
        .iter()
        .enumerate()
        .find(|(_, v)| v.tag() == tag)
        .ok_or_else(|| GenError::Internal(format!("no variant {tag}")))?;
    let mut key = vec![i64::try_from(position).unwrap_or(i64::MAX)];
    for field in variant.fields() {
        let value = field_of(value, field.name())?;
        key.push(
            match field.ty() {
                RustType::Int(_) => value.as_int().map(i64::from),
                RustType::Bool => value.as_bool().map(i64::from),
                RustType::Bits(_) => bits(&value).and_then(|b| i64::try_from(b).ok()),
                RustType::Enum(_)
                | RustType::Array(..)
                | RustType::Struct(_)
                | RustType::Union(_)
                | RustType::Opt(_)
                | RustType::Seq(..)
                | RustType::Subset(_)
                | RustType::Unknown => None,
            }
            .ok_or_else(|| {
                GenError::unsupported(format!("an ordering key for {}", field.name()), None)
            })?,
        );
    }
    Ok(key)
}

/// The set of integers `value` as a bitset.
fn bits(value: &Value) -> Option<u64> {
    let elements = value.elements().ok()?;
    elements.iter().try_fold(0_u64, |acc, v| {
        let bit = u32::try_from(v.as_int()?).ok()?;
        Some(acc | 1_u64.checked_shl(bit)?)
    })
}

/// The `tla-rs` value `value` of type `ty` as a Rust literal.
fn lit(printer: &Printer<'_>, value: &Value, ty: &RustType) -> Result<String, GenError> {
    let wrong = || GenError::Internal(format!("{value} is not a value of {ty:?}"));
    match ty {
        RustType::Int(_) => value.as_int().map(|v| v.to_string()).ok_or_else(wrong),
        RustType::Bool => value.as_bool().map(|v| v.to_string()).ok_or_else(wrong),
        RustType::Enum(name) => {
            if let Value::Str(text) = value {
                Ok(format!("{name}::{}", variant_name(text.as_str())))
            } else {
                Err(wrong())
            }
        }
        RustType::Bits(_) => bits(value).map(|b| b.to_string()).ok_or_else(wrong),
        RustType::Union(union) => {
            let tag = tag_of(value)?;
            let variants = printer.table().union_variants(union)?;
            let fields = variants
                .iter()
                .find(|v| v.tag() == tag)
                .map(TypeVariant::fields)
                .ok_or_else(wrong)?;
            let mut parts = Vec::new();
            for f in fields {
                let field = field_of(value, f.name())?;
                parts.push(format!(
                    "{}: {}",
                    snake(f.name()),
                    lit(printer, &field, f.ty())?
                ));
            }
            Ok(variant(union, &tag, &parts.join(", ")))
        }
        RustType::Array(..)
        | RustType::Struct(_)
        | RustType::Opt(_)
        | RustType::Seq(..)
        | RustType::Subset(_)
        | RustType::Unknown => Err(GenError::unsupported(format!("a literal of {ty:?}"), None)),
    }
}
