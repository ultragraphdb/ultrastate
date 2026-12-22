// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::Expr;

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// `set`, the domain of a field of a message, as the message holds its elements: a function
    /// or a subset on a range as its table, so that `=` of messages compares it on its domain.
    pub(crate) fn message_set(&self, set: Set, expr: &Expr, frame: &Frame) -> Read<Set> {
        let ty = set.element();
        if !self.schema.has_function(&ty) {
            return Ok(set);
        }
        let domain = match &set {
            Set::Functions(domain, to) if !self.schema.has_function(&to.element()) => domain,
            Set::Subsets(base) => base,
            _ => {
                let what = "a message with a field that holds functions or sets in other values";
                return Err(self.refuse(frame, expr, what));
            }
        };
        if domain.bounds().is_none() {
            let what = "a message with a function or a set on something else than a range";
            return Err(self.refuse(frame, expr, what));
        }
        Ok(Set::Tables(Box::new(set)))
    }

    /// `expr` as the value of a message's or an event's field of the type `ty`.
    pub(crate) fn sent(&mut self, expr: &Expr, frame: &Frame, ty: &Ty) -> Read<Term> {
        let Ty::Table(of) = ty else {
            return self.typed(expr, frame, ty);
        };
        let (first, last) = of
            .bounds()
            .ok_or_else(|| self.refuse(frame, expr, "a table on a set that is no range"))?;
        let function = self.typed(expr, frame, of)?;
        Ok(Term::Call(
            "tabulate".to_owned(),
            vec![first, last, function],
        ))
    }

    /// `value`, of the type `ty`, taken out of a message's or an event's field: a table as the
    /// function or the subset that it is of.
    pub(crate) fn taken_out(&self, value: Term, ty: Ty, expr: &Expr, frame: &Frame) -> Read<Value> {
        let Ty::Table(of) = ty else {
            return Ok(Value::of(value, ty));
        };
        let default = self.schema.default_of(&of.at_key());
        let (Some(default), Some((first, _))) = (default, of.bounds()) else {
            return Err(self.refuse(frame, expr, "a table of values of an unknown type"));
        };
        let function = Term::Call("look".to_owned(), vec![default, first, value]);
        Ok(Value::of(function, *of))
    }
}
