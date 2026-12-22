// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use super::Schema;
use crate::types::ir::{Term, Ty};

impl Schema {
    /// A value of the type `ty`, for a place where TLA+ gives none; `None` for a type of which no
    /// value is known.
    pub(crate) fn default_of(&self, ty: &Ty) -> Option<Term> {
        match ty {
            Ty::Int => Some(Term::Int(0)),
            Ty::Bool => Some(Term::Bool(false)),
            Ty::Enum(name) => {
                let (_, first) = self.enumeration(name)?.elements.first()?;
                Some(Term::name(first))
            }
            Ty::Record(name) => {
                let record = self.record(name)?;
                let fields = record.fields.iter().map(|field| self.default_of(&field.ty));
                Some(Term::Make(
                    record.make.clone(),
                    fields.collect::<Option<_>>()?,
                ))
            }
            Ty::Union(union) => {
                let first = self.of(*union).next()?;
                let fields = first
                    .fields
                    .iter()
                    .map(|(_, set)| self.default_of(&set.element()));
                Some(Term::Tagged(
                    first.name.clone(),
                    fields.collect::<Option<_>>()?,
                ))
            }
            Ty::Fun(_, to) => Some(Term::Lambda("x".to_owned(), Box::new(self.default_of(to)?))),
            Ty::Subset(_) => Some(Term::Lambda("x".to_owned(), Box::new(Term::Bool(false)))),
            Ty::Seq(_) | Ty::Table(_) => Some(Term::Sequence(Vec::new())),
            Ty::Tuple(types) => {
                let parts = types.iter().map(|part| self.default_of(part));
                Some(Term::Tuple(parts.collect::<Option<_>>()?))
            }
            Ty::Str | Ty::Out | Ty::SetOf(_) | Ty::Empty => None,
        }
    }
}
