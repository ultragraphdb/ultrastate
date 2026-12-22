// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use ultrastate_tla::{TlaType, Value};

use super::super::changed::{apply_error, elements};
use super::super::types_of::same;
use super::writer::Writer;
use crate::RocqError;
use crate::types::ir::Ty;

impl Writer<'_> {
    /// The function or the subset `value`, of the type `of`, whose type in TLA+ is `tla`, as the
    /// list of its values in the order of its domain.
    pub(super) fn table(&self, of: &Ty, value: &Value, tla: &TlaType) -> Result<String, RocqError> {
        let refuse = || RocqError::new(&format!("the table {value} of the type {of:?}"), None);
        let domain = match tla {
            TlaType::Function(function) => function.domain(),
            TlaType::Subset(element) => element,
            _ => return Err(refuse()),
        };
        let mut keys = self.types.all(domain)?;
        keys.sort_by_key(Value::as_int);
        let mut items = Vec::new();
        if matches!(tla, TlaType::Subset(_)) {
            let held = elements(value)?;
            let is_held = |key: &Value| held.iter().any(|item| same(item, key));
            items.extend(keys.iter().map(|key| is_held(key).to_string()));
        } else {
            for key in &keys {
                let held = apply_error(value.apply(key))?;
                items.push(self.value(&of.at_key(), &held)?);
            }
        }
        Ok(format!("[{}]", items.join("; ")))
    }
}
