// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_value::Symbol;

use super::Admission;
use crate::{Field, RecordType, TlaType, UnionType};

impl Admission {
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

    pub(super) fn admits_union(&self, union: &UnionType, value: &Value) -> bool {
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

    pub(super) fn admits_function(&self, domain: &TlaType, range: &TlaType, value: &Value) -> bool {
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
