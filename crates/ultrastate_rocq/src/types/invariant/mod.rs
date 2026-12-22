// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod split;
mod typed;

use crate::RocqError;
use crate::types::ir::Term;
use crate::types::reader::Reader;
use crate::types::schema::{Definition, Schema};

/// A conjunct of the invariant: what one group of lemmas proves of every step.
#[derive(Clone, Debug)]
pub(crate) struct Conjunct {
    pub(crate) name: String,
    pub(crate) term: Term,
    /// Whether it is a conjunct of `TypeOK`, which every lemma may assume.
    pub(crate) is_typing: bool,
}

/// The inductive invariant, taken apart.
#[derive(Debug)]
pub(crate) struct Invariant {
    pub(crate) conjuncts: Vec<Conjunct>,
    /// The definitions that the conjuncts use and the specification does not.
    pub(crate) definitions: Vec<Definition>,
    /// The specification's declarations and those definitions.
    pub(crate) schema: Schema,
}

impl Invariant {
    /// The invariant that the definition `name` states, read by `reader`, which has read the
    /// specification.
    pub(crate) fn read(reader: &mut Reader<'_>, name: &str) -> Result<Self, RocqError> {
        let known = reader.schema.definitions.len();
        let def = reader.named(name)?;
        let whole = reader.require(def, &[])?;
        let mut conjuncts = split::conjuncts(&reader.schema, &whole)?;
        for conjunct in &mut conjuncts {
            let _outer = reader.names.begin();
            if conjunct.is_typing {
                conjunct.term = typed::term(&conjunct.term, &mut reader.names);
            }
            conjunct.name = reader
                .names
                .global(&conjunct.name, &format!("{}_part", conjunct.name));
        }
        let read = reader.schema.definitions.split_off(known);
        let mut definitions: Vec<Definition> = Vec::new();
        for definition in read.into_iter().rev() {
            let is_used = conjuncts
                .iter()
                .any(|conjunct| uses(&conjunct.term, &definition.name))
                || definitions
                    .iter()
                    .any(|user| user.mentions(&definition.name));
            if is_used {
                definitions.push(definition);
            }
        }
        definitions.reverse();
        let mut schema = reader.schema.clone();
        schema.definitions.extend(definitions.iter().cloned());
        Ok(Self {
            conjuncts,
            definitions,
            schema,
        })
    }
}

/// Whether `term` uses the definition `name`.
fn uses(term: &Term, name: &str) -> bool {
    term.any(&|inner| inner.is_use_of(name))
}
