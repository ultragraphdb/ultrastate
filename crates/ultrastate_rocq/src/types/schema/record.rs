// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use crate::types::ir::{Set, Term, Ty};

/// A field of a record: its name in the specification, its projection, its domain and its type.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    pub(crate) name: String,
    pub(crate) projection: String,
    pub(crate) set: Set,
    pub(crate) ty: Ty,
}

/// A set of records as a record type.
#[derive(Clone, Debug)]
pub(crate) struct Record {
    pub(crate) name: String,
    pub(crate) make: String,
    pub(crate) fields: Vec<Field>,
    /// The values the set holds beside those of the record set.
    pub(crate) others: Vec<Term>,
}

impl Record {
    /// The place and the field of the name `name` in the specification.
    pub(crate) fn field(&self, name: &str) -> Option<(usize, &Field)> {
        let mut fields = self.fields.iter().enumerate();
        fields.find(|(_, field)| field.name == name)
    }

    /// Whether the fields are those of `names`, in any order.
    pub(crate) fn has_fields(&self, names: &[&str]) -> bool {
        names.len() == self.fields.len() && names.iter().all(|name| self.field(name).is_some())
    }
}
