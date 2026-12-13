// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::Field;

/// A set of records with the same fields, `[me : Priest, ...]`, and the record a definition
/// declares for "none" beside it, as `NoVote` in `{NoVote} \cup [got : {TRUE}, ...]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordType {
    name: Option<String>,
    fields: Vec<Field>,
    sentinel: Option<String>,
}

impl RecordType {
    /// The records with `fields`, named by `name` if a definition names them, with the sentinel
    /// record defined as `sentinel`.
    #[must_use]
    pub fn new(name: Option<&str>, fields: Vec<Field>, sentinel: Option<&str>) -> Self {
        Self {
            name: name.map(str::to_owned),
            fields,
            sentinel: sentinel.map(str::to_owned),
        }
    }

    /// The definition that names the set.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The fields, in the specification's order.
    #[must_use]
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    /// The field `name`.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name() == name)
    }

    /// The definition of the sentinel record.
    #[must_use]
    pub fn sentinel(&self) -> Option<&str> {
        self.sentinel.as_deref()
    }
}
