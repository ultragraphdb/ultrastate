// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

mod arm_walk_calls;
mod arm_walk_places;
mod arm_walk_values;

use syn::{Expr, Pat};

use crate::types::value_source::ValueSource;
use crate::{ArmReads, CoreSource};

/// The variables in scope with their sources, the innermost last.
type Scope = Vec<(String, ValueSource)>;

/// A walk of one arm of `step` that collects the reads of its node.
pub(crate) struct ArmWalk<'a> {
    source: &'a CoreSource,
    reads: ArmReads,
    scope: Scope,
    /// The functions entered and not yet left.
    entered: Vec<String>,
}

impl<'a> ArmWalk<'a> {
    /// The walk of the arm `tag` of `source`'s `step`.
    pub(crate) fn new(source: &'a CoreSource, tag: String) -> Self {
        Self {
            source,
            reads: ArmReads::new(tag),
            scope: Scope::new(),
            entered: Vec::new(),
        }
    }

    /// Walks `body`, in which `node` names the node and `pat` binds parts of the event.
    pub(crate) fn arm(&mut self, node: &str, pat: Option<&Pat>, body: &Expr) {
        self.scope.push((node.to_owned(), ValueSource::Node));
        if let Some(pat) = pat {
            self.bind(pat);
        }
        let result = self.value(body);
        // The node, or a struct that holds it, is the next node passed on, which reads nothing.
        if !matches!(result, ValueSource::Node | ValueSource::Holds) {
            self.used(result);
        }
    }

    /// The reads collected.
    pub(crate) fn into_reads(self) -> ArmReads {
        self.reads
    }

    /// Records a value of source `source` as read.
    fn used(&mut self, source: ValueSource) {
        match source {
            ValueSource::Node | ValueSource::Holds => {
                self.reads
                    .read_whole(|| "a use of the whole node".to_owned());
            }
            ValueSource::Field(field) | ValueSource::Place(field) => self.reads.read(field),
            ValueSource::Other => {}
        }
    }

    /// Records the node as read whole, for `what` is not followed.
    fn unknown(&mut self, what: &str) -> ValueSource {
        self.reads.read_whole(|| format!("{what} is not followed"));
        ValueSource::Other
    }

    /// Binds the variables of `pat` to parts of a value already read.
    fn bind(&mut self, pat: &Pat) {
        match pat {
            Pat::Ident(name) => {
                if let Some((_, inner)) = &name.subpat {
                    self.bind(inner);
                }
                self.scope
                    .push((name.ident.to_string(), ValueSource::Other));
            }
            Pat::Reference(inner) => self.bind(&inner.pat),
            Pat::Paren(inner) => self.bind(&inner.pat),
            Pat::Type(inner) => self.bind(&inner.pat),
            Pat::Or(cases) => cases.cases.iter().for_each(|case| self.bind(case)),
            Pat::Tuple(items) => items.elems.iter().for_each(|item| self.bind(item)),
            Pat::TupleStruct(items) => items.elems.iter().for_each(|item| self.bind(item)),
            Pat::Struct(fields) => fields.fields.iter().for_each(|field| self.bind(&field.pat)),
            Pat::Wild(_) | Pat::Rest(_) | Pat::Lit(_) | Pat::Path(_) | Pat::Range(_) => {}
            _ => {
                let _other = self.unknown("a pattern");
            }
        }
    }
}
