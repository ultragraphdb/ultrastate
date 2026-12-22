// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! What a translation declares: enumerations, records, messages, events and definitions.

mod constructor;
mod default;
mod definition;
mod enumeration;
mod record;

pub(crate) use constructor::Constructor;
pub(crate) use definition::{Body, Definition};
pub(crate) use enumeration::Enumeration;
pub(crate) use record::{Field, Record};

use crate::types::ir::{Set, Term, Ty, UnionTy};

/// The declarations read so far, each after those it uses.
#[derive(Clone, Debug, Default)]
pub(crate) struct Schema {
    /// Each constant with its type.
    pub(crate) constants: Vec<(String, Ty)>,
    /// Each name given to a set `0..(k - 1)`, with `k`.
    pub(crate) members: Vec<(String, Term)>,
    pub(crate) enumerations: Vec<Enumeration>,
    pub(crate) records: Vec<Record>,
    pub(crate) constructors: Vec<Constructor>,
    pub(crate) definitions: Vec<Definition>,
}

impl Schema {
    pub(crate) fn record(&self, name: &str) -> Option<&Record> {
        self.records.iter().find(|record| record.name == name)
    }

    /// The domain of the field with the projection `projection`.
    pub(crate) fn domain(&self, projection: &str) -> Option<&Set> {
        let mut fields = self.records.iter().flat_map(|record| &record.fields);
        let found = fields.find(|field| field.projection == projection);
        found.map(|field| &field.set)
    }

    pub(crate) fn enumeration(&self, name: &str) -> Option<&Enumeration> {
        self.enumerations.iter().find(|item| item.name == name)
    }

    /// The constructor of Rocq name `name`.
    pub(crate) fn constructor(&self, name: &str) -> Option<&Constructor> {
        self.constructors.iter().find(|item| item.name == name)
    }

    /// The constructors of the messages or of the events.
    pub(crate) fn of(&self, union: UnionTy) -> impl Iterator<Item = &Constructor> {
        self.constructors
            .iter()
            .filter(move |item| item.union == union)
    }

    /// The types of the fields of the record `name`.
    pub(crate) fn field_types(&self, name: &str) -> Vec<Ty> {
        let record = self.record(name);
        record.map_or_else(Vec::new, |record| {
            record.fields.iter().map(|field| field.ty.clone()).collect()
        })
    }

    /// Whether Rocq's `=` on `ty` tells apart what TLA+ does not.
    pub(crate) fn has_function(&self, ty: &Ty) -> bool {
        if let Ty::Union(union) = ty {
            let mut sets = self.of(*union).flat_map(|item| item.fields.iter());
            return sets.any(|(_, set)| self.has_function(&set.element()));
        }
        ty.has_function(&|name| self.field_types(name))
    }

    /// The constructors that the elements of `set` have, if it is a set of messages or events.
    pub(crate) fn constructors_in(&self, set: &Set) -> Option<Vec<Constructor>> {
        if let Set::Cases(_, names) = set {
            return Some(
                names
                    .iter()
                    .filter_map(|name| self.constructor(name).cloned())
                    .collect(),
            );
        }
        if let Ty::Union(union) = set.element() {
            return Some(self.of(union).cloned().collect());
        }
        None
    }
}
