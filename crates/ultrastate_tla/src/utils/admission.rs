// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashMap;

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use crate::{Field, RecordType, TlaModel, TlaType, UnionType};

/// Membership of values in `TLA-core` types, decided from the type without enumerating the set,
/// with the values of the sentinel records the types declare.
pub(crate) struct Admission {
    sentinels: HashMap<String, Value>,
}

impl Admission {
    /// The membership test for `types`, with the value of each sentinel record they declare.
    ///
    /// # Errors
    /// The sentinel's name and `tla-rs`'s message when a sentinel does not evaluate.
    pub(crate) fn new(model: &TlaModel, types: &[&TlaType]) -> Result<Self, String> {
        let mut names = Vec::new();
        for ty in types {
            sentinel_names(ty, &mut names);
        }
        let mut sentinels = HashMap::new();
        for name in names {
            let Some(def) = model.module().definition(&name) else {
                return Err(format!("the sentinel {name} is not defined"));
            };
            let value = model
                .eval_definition(def)
                .map_err(|message| format!("the sentinel {name}: {message}"))?;
            let _previous = sentinels.insert(name, value);
        }
        Ok(Self { sentinels })
    }

    /// The value of the sentinel record `name`.
    pub(crate) fn sentinel(&self, name: &str) -> Option<&Value> {
        self.sentinels.get(name)
    }

    /// Whether `value` is a value of `ty`.
    pub(crate) fn admits(&self, ty: &TlaType, value: &Value) -> bool {
        match ty {
            TlaType::Bool(values) => value.as_bool().is_some_and(|b| values.contains(&b)),
            TlaType::Int(domain) => value
                .as_int()
                .is_some_and(|n| domain.values().binary_search(&i64::from(n)).is_ok()),
            TlaType::Enum(strings) => {
                matches!(value, Value::Str(text) if strings.values().iter().any(|s| s == text.as_str()))
            }
            TlaType::Subset(element) => {
                value.is_set()
                    && value
                        .elements()
                        .is_ok_and(|items| items.iter().all(|item| self.admits(element, item)))
            }
            TlaType::Function(function) => {
                self.admits_function(function.domain(), function.range(), value)
            }
            TlaType::Tuple(items) => {
                if let Value::Tuple(values) = value {
                    values.len() == items.len()
                        && items
                            .iter()
                            .zip(values.iter())
                            .all(|(t, v)| self.admits(t, v))
                } else {
                    false
                }
            }
            TlaType::Record(record) => self.record_outside(record, value).is_none(),
            TlaType::Union(union) => self.admits_union(union, value),
        }
    }

    /// `None` if `value` is a record of `record`, its sentinel included; otherwise why it is
    /// not: the first field outside its type, or fields other than the type's.
    pub(crate) fn record_outside(&self, record: &RecordType, value: &Value) -> Option<String> {
        let is_sentinel = record
            .sentinel()
            .and_then(|name| self.sentinel(name))
            .is_some_and(|sentinel| sentinel.equals(value).unwrap_or(false));
        if is_sentinel {
            return None;
        }
        self.fields_outside(record.fields(), 0, value)
    }

    fn admits_union(&self, union: &UnionType, value: &Value) -> bool {
        let Ok(Value::Str(tag)) = value.field(Symbol::intern("tag")) else {
            return false;
        };
        union
            .variant(tag.as_str())
            .is_some_and(|variant| self.fields_outside(variant.fields(), 1, value).is_none())
    }

    /// `None` if `value` is a record with exactly `fields` and `extra` more fields, each of
    /// `fields` of its type; otherwise why it is not.
    fn fields_outside(&self, fields: &[Field], extra: usize, value: &Value) -> Option<String> {
        let Value::Func(function) = value else {
            return Some(format!("{value} is not a record"));
        };
        if function.keys.len() != fields.len() + extra {
            return Some(format!("{value} has other fields"));
        }
        fields
            .iter()
            .find_map(|field| match value.field(Symbol::intern(field.name())) {
                Ok(item) if self.admits(field.ty(), &item) => None,
                Ok(item) => Some(format!("its field {} is {item}", field.name())),
                Err(_) => Some(format!("{value} has no field {}", field.name())),
            })
    }

    fn admits_function(&self, domain: &TlaType, range: &TlaType, value: &Value) -> bool {
        if !value.is_function() {
            return false;
        }
        let Ok(keys) = value.domain().and_then(|keys| keys.elements()) else {
            return false;
        };
        let size = domain.cardinality();
        size == u128::try_from(keys.len()).ok()
            && keys.iter().all(|key| {
                self.admits(domain, key)
                    && value.apply(key).is_ok_and(|item| self.admits(range, &item))
            })
    }
}

/// Collects the names of the sentinel records `ty` declares, each once.
fn sentinel_names(ty: &TlaType, names: &mut Vec<String>) {
    match ty {
        TlaType::Bool(_) | TlaType::Int(_) | TlaType::Enum(_) => {}
        TlaType::Subset(element) => sentinel_names(element, names),
        TlaType::Function(function) => {
            sentinel_names(function.domain(), names);
            sentinel_names(function.range(), names);
        }
        TlaType::Tuple(items) => items.iter().for_each(|item| sentinel_names(item, names)),
        TlaType::Record(record) => {
            if let Some(name) = record.sentinel()
                && !names.iter().any(|known| known == name)
            {
                names.push(name.to_owned());
            }
            record
                .fields()
                .iter()
                .for_each(|field| sentinel_names(field.ty(), names));
        }
        TlaType::Union(union) => {
            for variant in union.variants() {
                variant
                    .fields()
                    .iter()
                    .for_each(|field| sentinel_names(field.ty(), names));
            }
        }
    }
}
