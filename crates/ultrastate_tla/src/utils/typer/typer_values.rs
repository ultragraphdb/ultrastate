// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_eval::Value;
use tla_tools_resolve::{Expr, ExprKind};

use crate::{EnumType, IntDomain, RecordType, TlaType, UnionType};

/// The elements of an evaluated set, by the kind they share.
pub(super) enum Elements {
    Ints(Vec<i64>),
    Strings(Vec<String>),
    Bools(Vec<bool>),
    Records,
    Other,
}

impl Elements {
    /// The kind `elements` share, with their values if they are integers, strings or booleans.
    pub(super) fn of(elements: &[Value]) -> Self {
        if let Some(values) = elements
            .iter()
            .map(Value::as_int)
            .collect::<Option<Vec<_>>>()
        {
            return Self::Ints(values.into_iter().map(i64::from).collect());
        }
        let strings = elements.iter().map(|element| {
            if let Value::Str(text) = element {
                Some(text.as_str().to_owned())
            } else {
                None
            }
        });
        if let Some(strings) = strings.collect::<Option<Vec<_>>>() {
            return Self::Strings(strings);
        }
        if let Some(booleans) = elements.iter().map(Value::as_bool).collect() {
            return Self::Bools(booleans);
        }
        if elements.iter().all(is_record) {
            return Self::Records;
        }
        Self::Other
    }

    /// Why an evaluated set of these elements has no `TLA-core` type.
    pub(super) fn refusal(&self) -> &'static str {
        match self {
            Self::Ints(_) => "integers",
            Self::Strings(_) => {
                "strings, which TLA-core types only as an enumeration of string literals"
            }
            Self::Bools(_) => {
                "booleans, which TLA-core types only as BOOLEAN or an enumeration of TRUE and FALSE"
            }
            Self::Records => "records, which TLA-core types only as a record set [f : S]",
            Self::Other => "neither integers, strings, records nor booleans",
        }
    }
}

/// Whether `value` is a record: a function whose keys are strings.
pub(super) fn is_record(value: &Value) -> bool {
    if let Value::Func(function) = value {
        function
            .written_entries()
            .all(|(key, _)| matches!(key, Value::Str(_)))
    } else {
        false
    }
}

/// `ty` named `name`, if its kind carries a name.
pub(super) fn renamed(ty: TlaType, name: &str) -> TlaType {
    match ty {
        TlaType::Int(domain) => TlaType::Int(IntDomain::new(
            Some(name),
            domain.values().to_vec(),
            domain.sentinel().cloned(),
        )),
        TlaType::Enum(strings) => {
            TlaType::Enum(EnumType::new(Some(name), strings.values().to_vec()))
        }
        TlaType::Record(record) => TlaType::Record(RecordType::new(
            Some(name),
            record.fields().to_vec(),
            record.sentinel(),
        )),
        TlaType::Union(union) => {
            TlaType::Union(UnionType::new(Some(name), union.variants().to_vec()))
        }
        other @ (TlaType::Bool(_)
        | TlaType::Subset(_)
        | TlaType::Function(_)
        | TlaType::Tuple(_)
        | TlaType::Seq(_)) => other,
    }
}

/// The strings of `items`, each once, in the order written, if each is a string literal.
pub(super) fn string_items(items: &[Expr]) -> Option<Vec<String>> {
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        let ExprKind::Str(text) = &item.kind else {
            return None;
        };
        if !strings.iter().any(|known| known == text.as_str()) {
            strings.push(text.as_str().to_owned());
        }
    }
    Some(strings)
}

/// The booleans of `items`, each once and `FALSE` first, if each is a boolean literal.
pub(super) fn bool_items(items: &[Expr]) -> Option<Vec<bool>> {
    let mut booleans = items
        .iter()
        .map(|item| {
            if let ExprKind::Bool(value) = &item.kind {
                Some(*value)
            } else {
                None
            }
        })
        .collect::<Option<Vec<bool>>>()?;
    booleans.sort_unstable();
    booleans.dedup();
    Some(booleans)
}
