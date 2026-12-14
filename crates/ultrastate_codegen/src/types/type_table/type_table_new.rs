// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_value::{Symbol, Value};
use ultrastate_tla::{RecordType, TlaModel, TlaType};

use crate::utils::names::{pascal, snake};
use crate::utils::wrap::method_doc;
use crate::{GenError, IntRange, RustType, TypeDef, TypeField, TypeTable};

/// A sentinel record: its definition's name and its fields, in the record's order, as Rust
/// literals.
pub(super) type Sentinel = (String, Vec<String>);

/// The most parameters `clippy::too_many_arguments` admits.
const MOST_PARAMETERS: usize = 7;

impl TypeTable {
    /// The sentinel record `record` declares, if any, evaluated in `model`.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when the sentinel does not evaluate to a record whose every
    /// field is an integer, a Boolean or a string of an enumeration.
    pub(super) fn sentinel(
        model: &TlaModel,
        record: &RecordType,
    ) -> Result<Option<Sentinel>, GenError> {
        let Some(name) = record.sentinel() else {
            return Ok(None);
        };
        let refused =
            |why: &str| GenError::unsupported(format!("the sentinel {name}: {why}"), None);
        let value = model
            .module()
            .definition(name)
            .ok_or_else(|| refused("not defined"))
            .and_then(|def| model.eval_definition(def).map_err(|why| refused(&why)))?;
        let mut literals = Vec::new();
        for field in record.fields() {
            let item = value
                .field(Symbol::intern(field.name()))
                .map_err(|_| refused(&format!("no field {}", field.name())))?;
            literals.push(literal(field.ty(), &item).ok_or_else(|| {
                refused(&format!(
                    "the field {} is {item}, not an integer, a Boolean or a string of an \
                     enumeration",
                    field.name()
                ))
            })?);
        }
        Ok(Some((name.to_owned(), literals)))
    }

    /// `try_new` of the struct `def` of `fields`: the record of the given field values, `None`
    /// when one lies outside its set unless they are those of the sentinel record. An integer
    /// is passed as `i32`.
    ///
    /// # Errors
    /// [`GenError::Internal`] for a field type no expression fixed.
    pub(super) fn constructor_code(
        &self,
        def: &TypeDef,
        fields: &[TypeField],
    ) -> Result<String, GenError> {
        let typed = self.records.get(def.name());
        let mut params = Vec::new();
        let mut checks = Vec::new();
        let mut inits = Vec::new();
        for field in fields {
            let f = snake(field.name());
            let tla = typed
                .and_then(|(record, _)| record.field(field.name()))
                .map(ultrastate_tla::Field::ty);
            params.push(format!("{f}: {}", field.ty().compute_type()?));
            checks.extend(self.condition(field.ty(), tla, &f, 0));
            inits.push(if field.ty().is_int() {
                format!("{f}: {}", field.ty().store(&f))
            } else {
                f
            });
        }
        let mut valid = checks.join(" && ");
        let sentinel = typed.and_then(|(_, sentinel)| sentinel.as_ref());
        let doc = match sentinel {
            Some((name, literals)) if !valid.is_empty() => {
                let same: Vec<String> = fields
                    .iter()
                    .zip(literals)
                    .map(|(field, value)| equals(&snake(field.name()), value))
                    .collect();
                valid = format!("({valid}) || ({})", same.join(" && "));
                format!("`None` unless each lies in its set or the record is `{name}`")
            }
            Some(_) | None if valid.is_empty() => {
                "never `None`, as every value of each field's type lies in its set".to_owned()
            }
            Some(_) | None => "`None` when one lies outside its set".to_owned(),
        };
        let check = if valid.is_empty() {
            String::new()
        } else {
            format!(
                "        let valid = {valid};\n        if !valid {{\n            return None;\n        }}\n"
            )
        };
        let expect = if fields.len() > MOST_PARAMETERS {
            "    #[expect(clippy::too_many_arguments, reason = \"a parameter per field\")]\n"
        } else {
            ""
        };
        Ok(format!(
            "{}    #[must_use]\n{expect}    pub fn try_new({}) -> Option<Self> {{\n{check}        Some(Self {{ {} }})\n    }}",
            method_doc(&format!("The record of these field values; {doc}.")),
            params.join(", "),
            inits.join(", ")
        ))
    }

    /// The condition that `code`, a value of the Rust type `rust` and the TLA+ type `tla` if
    /// known, lies in its set; `None` when every value of `rust` does. `depth` numbers the
    /// bindings of nested arrays.
    pub(super) fn condition(
        &self,
        rust: &RustType,
        tla: Option<&TlaType>,
        code: &str,
        depth: usize,
    ) -> Option<String> {
        match rust {
            RustType::Int(range) => {
                let values = match tla {
                    Some(TlaType::Int(domain)) => domain.values().to_vec(),
                    Some(_) | None => (range.lo()..=range.hi()).collect(),
                };
                Some(within(&values, code))
            }
            RustType::Bool => match tla {
                Some(TlaType::Bool(values)) if values.len() == 1 => {
                    Some(if values.contains(&true) {
                        code.to_owned()
                    } else {
                        format!("!{code}")
                    })
                }
                Some(_) | None => None,
            },
            RustType::Bits(domain) => {
                let values = match tla {
                    Some(TlaType::Subset(element)) => {
                        let TlaType::Int(d) = &**element else {
                            return None;
                        };
                        d.values().to_vec()
                    }
                    Some(_) | None => self.domains.get(domain)?.clone(),
                };
                self.mask(&values, code)
            }
            RustType::Array(_, element) => {
                let range = match tla {
                    Some(TlaType::Function(function)) => Some(function.range()),
                    Some(_) | None => None,
                };
                let item = format!("item{depth}");
                let inner = self.condition(element, range, &element.load(&item), depth + 1)?;
                Some(format!("{code}.iter().all(|&{item}| {inner})"))
            }
            RustType::Enum(_)
            | RustType::Struct(_)
            | RustType::Union(_)
            | RustType::Opt(_)
            | RustType::Seq(..)
            | RustType::Subset(_)
            | RustType::Unknown => None,
        }
    }

    /// The condition that the `Set` `code` holds only elements of `values`; `None` when every
    /// bit of `Set` is one of them.
    fn mask(&self, values: &[i64], code: &str) -> Option<String> {
        let positions = self.set_values.map_or(1, |r| r.hi().saturating_add(1));
        let width = match positions {
            i64::MIN..=8 => 8,
            9..=16 => 16,
            17..=32 => 32,
            _ => 64,
        };
        let full = values.len() == width && within_bits(values, width);
        let mask = values
            .iter()
            .filter_map(|v| u32::try_from(*v).ok())
            .filter_map(|v| 1_u64.checked_shl(v))
            .fold(0_u64, |all, bit| all | bit);
        (!full).then(|| format!("({code} & !{mask}) == 0"))
    }
}

/// Whether `values` are exactly `0..width`.
fn within_bits(values: &[i64], width: usize) -> bool {
    (0_i64..).zip(values).take(width).all(|(i, v)| i == *v)
}

/// The condition that the `i32` `code` is one of `values`, ascending.
fn within(values: &[i64], code: &str) -> String {
    let range = IntRange::new(
        values.first().copied().unwrap_or_default(),
        values.last().copied().unwrap_or_default(),
    );
    let consecutive = usize::try_from(range.hi() - range.lo()).ok() == values.len().checked_sub(1);
    match values {
        [one] => format!("{code} == {one}"),
        _ if consecutive => format!("({}..={}).contains(&{code})", range.lo(), range.hi()),
        _ => format!(
            "[{}].contains(&{code})",
            values
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// The condition that `field` equals the Rust literal `value`.
fn equals(field: &str, value: &str) -> String {
    match value {
        "true" => field.to_owned(),
        "false" => format!("!{field}"),
        _ => format!("{field} == {value}"),
    }
}

/// `item`, a field of the type `ty`, as a Rust literal: an integer, a Boolean, or the variant of
/// an enumeration's string; `None` for another value.
fn literal(ty: &TlaType, item: &Value) -> Option<String> {
    if let Some(n) = item.as_int() {
        return Some(n.to_string());
    }
    if let Some(b) = item.as_bool() {
        return Some(b.to_string());
    }
    match (ty, item) {
        (TlaType::Enum(strings), Value::Str(text)) => {
            Some(format!("{}::{}", strings.name()?, pascal(text.as_str())))
        }
        _ => None,
    }
}
