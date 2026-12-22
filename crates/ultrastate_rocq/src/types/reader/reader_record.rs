// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_ast::Symbol;
use tla_tools_resolve::{Expr, ExprKind};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Term, Ty, UnionTy};

impl Reader<'_> {
    /// `[f |-> a, ...]`: a message where a field is `tag`, a step's result, or a record.
    pub(crate) fn record(
        &mut self,
        fields: &[(Symbol, Expr)],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        if let Some(tag) = written(fields, "tag") {
            return self.message(tag, fields, expr, frame, want);
        }
        let result = (written(fields, "node"), written(fields, "out"));
        if let ((Some(node), Some(out)), 2) = (result, fields.len()) {
            let node = self.typed(node, frame, &Ty::Record("Node".to_owned()))?;
            let messages = Ty::Seq(Box::new(Ty::Union(UnionTy::Message)));
            let out = self.typed(out, frame, &messages)?;
            return Ok(Value::Term(
                Term::Make("mkOut".to_owned(), vec![node, out]),
                Ty::Out,
            ));
        }
        let names: Vec<&str> = fields.iter().map(|(name, _)| name.as_str()).collect();
        let by_place = if let Some(Ty::Record(name)) = want {
            self.schema.record(name)
        } else {
            None
        };
        let found = by_place.or_else(|| {
            self.schema
                .records
                .iter()
                .find(|record| record.has_fields(&names))
        });
        let Some(record) = found.filter(|record| record.has_fields(&names)).cloned() else {
            return Err(self.refuse(
                frame,
                expr,
                "a record of no record type that a definition names",
            ));
        };
        let mut terms = Vec::new();
        for field in &record.fields {
            let value = written(fields, &field.name)
                .ok_or_else(|| self.refuse(frame, expr, "a record without a field"))?;
            terms.push(self.typed(value, frame, &field.ty)?);
        }
        Ok(Value::Term(
            Term::Make(record.make, terms),
            Ty::Record(record.name),
        ))
    }

    /// `[tag |-> tag, f |-> a, ...]`, a message or an event.
    fn message(
        &mut self,
        tag: &Expr,
        fields: &[(Symbol, Expr)],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let union = if let Some(Ty::Union(union)) = want {
            *union
        } else {
            UnionTy::Message
        };
        let ExprKind::Str(tag) = &tag.kind else {
            return Err(self.refuse(frame, expr, "a tag that is not a string"));
        };
        let found = self
            .schema
            .of(union)
            .find(|item| item.tag == tag.as_str())
            .cloned();
        let constructor = found.ok_or_else(|| {
            self.refuse(frame, expr, &format!("the unknown tag {:?}", tag.as_str()))
        })?;
        if constructor.fields.len() + 1 != fields.len() {
            let what = "a message without exactly the fields of its tag";
            return Err(self.refuse(frame, expr, what));
        }
        let mut terms = Vec::new();
        for (name, set) in &constructor.fields {
            let value = written(fields, name)
                .ok_or_else(|| self.refuse(frame, expr, &format!("a message without {name}")))?;
            terms.push(self.sent(value, frame, &set.element())?);
        }
        let term = Term::Tagged(constructor.name, terms);
        Ok(Value::Term(term, Ty::Union(union)))
    }

    /// `record.field`.
    pub(crate) fn selected(
        &mut self,
        record: &Expr,
        field: &str,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        let (term, ty) = self.term(record, frame, None)?;
        if let Ty::Record(name) = &ty {
            let found = self
                .schema
                .record(name)
                .and_then(|known| known.field(field));
            let (place, found) = found
                .ok_or_else(|| self.refuse(frame, expr, &format!("no field {field} in {name}")))?;
            return Ok(Value::of(
                Term::field(&found.projection, place, term),
                found.ty.clone(),
            ));
        }
        if ty == Ty::Out {
            return match field {
                "node" => Ok(Value::Term(
                    Term::field("node", 0, term),
                    Ty::Record("Node".to_owned()),
                )),
                "out" => {
                    let messages = Ty::Seq(Box::new(Ty::Union(UnionTy::Message)));
                    Ok(Value::Term(Term::field("out", 1, term), messages))
                }
                _ => Err(self.refuse(frame, expr, &format!("no field {field} in a step's result"))),
            };
        }
        let Term::Tagged(name, values) = &term else {
            return Err(self.refuse(
                frame,
                expr,
                &format!("the field {field} of a value whose fields are not known"),
            ));
        };
        let Some(constructor) = self.schema.constructor(name) else {
            return Err(self.refuse(frame, expr, "an unknown message"));
        };
        if field == "tag" {
            return Ok(Value::Term(Term::Str(constructor.tag.clone()), Ty::Str));
        }
        let mut fields = constructor.fields.iter().zip(values);
        let found = fields.find(|((known, _), _)| known == field);
        let ((_, set), value) = found
            .ok_or_else(|| self.refuse(frame, expr, &format!("no field {field} in {name}")))?;
        let (value, ty) = (value.clone(), set.element());
        self.taken_out(value, ty, expr, frame)
    }
}

/// The value that a record gives the field `name`.
fn written<'e>(fields: &'e [(Symbol, Expr)], name: &str) -> Option<&'e Expr> {
    let found = fields.iter().find(|(field, _)| field.as_str() == name);
    found.map(|(_, value)| value)
}
