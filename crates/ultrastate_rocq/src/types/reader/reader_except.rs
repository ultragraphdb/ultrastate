// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{ExceptKey, ExceptUpdate, Expr};

use super::reader_call::is_short;
use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Term, Ty};

impl Reader<'_> {
    /// `[base EXCEPT !.f = a, ![k] = b, ...]`.
    pub(crate) fn except(
        &mut self,
        base: &Expr,
        updates: &[ExceptUpdate],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let (mut term, ty) = self.term(base, frame, want)?;
        if !is_short(&term) && !matches!(term, Term::Make(..)) {
            let names = &mut self.names;
            term = self.lets.share("t", term, |name| names.local(name));
        }
        for update in updates {
            term = self.updated(term, &ty, &update.path, update, expr, frame)?;
        }
        Ok(Value::Term(term, ty))
    }

    /// `term`, of type `ty`, with the update at the end of `path` made.
    fn updated(
        &mut self,
        term: Term,
        ty: &Ty,
        path: &[ExceptKey],
        update: &ExceptUpdate,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Term> {
        let Some((key, rest)) = path.split_first() else {
            let inner = frame.with(update.at, Value::of(term, ty.clone()));
            return self.typed(&update.value, &inner, ty);
        };
        match (key, ty) {
            (ExceptKey::Field(field), Ty::Record(name)) => {
                let record = self.schema.record(name).cloned();
                let record = record.ok_or_else(|| self.refuse(frame, expr, "an unknown record"))?;
                let Some((place, changed)) = record.field(field.as_str()) else {
                    return Err(self.refuse(
                        frame,
                        expr,
                        &format!("no field {} in {name}", field.as_str()),
                    ));
                };
                let fields = record.fields.iter().enumerate();
                let mut values: Vec<Term> = fields
                    .map(|(at, kept)| Term::field(&kept.projection, at, term.clone()))
                    .collect();
                let new = self.updated(
                    values[place].clone(),
                    &changed.ty,
                    rest,
                    update,
                    expr,
                    frame,
                )?;
                values[place] = new;
                Ok(Term::Make(record.make, values))
            }
            (ExceptKey::Apply(args), Ty::Fun(_, to)) => {
                let [at] = args.as_slice() else {
                    return Err(self.refuse(frame, expr, "a function of more than one argument"));
                };
                let at = self.integer(at, frame)?;
                let old = Term::index(term.clone(), at.clone());
                let new = self.updated(old, to, rest, update, expr, frame)?;
                Ok(Term::Update(Box::new(term), Box::new(at), Box::new(new)))
            }
            (ExceptKey::Field(_) | ExceptKey::Apply(_), _) => {
                Err(self.refuse(frame, expr, "an EXCEPT on what is no record or function"))
            }
        }
    }
}
