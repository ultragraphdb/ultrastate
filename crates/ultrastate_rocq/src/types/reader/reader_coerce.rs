// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::Expr;

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// `expr` as a value of a type, a set as the function that tells its elements.
    pub(crate) fn term(
        &mut self,
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<(Term, Ty)> {
        match self.value(expr, frame, want)? {
            Value::Term(term, ty) => Ok((term, ty)),
            Value::Set(set) => self.held(set, want, expr, frame),
        }
    }

    /// `expr` as a value of the type `ty`.
    pub(crate) fn typed(&mut self, expr: &Expr, frame: &Frame, ty: &Ty) -> Read<Term> {
        let (term, found) = self.term(expr, frame, Some(ty))?;
        if found.same(ty) {
            Ok(term)
        } else {
            let what = format!("a value of another type than its place: {found:?} for {ty:?}");
            Err(self.refuse(frame, expr, &what))
        }
    }

    pub(crate) fn boolean(&mut self, expr: &Expr, frame: &Frame) -> Read<Term> {
        self.typed(expr, frame, &Ty::Bool)
    }

    pub(crate) fn integer(&mut self, expr: &Expr, frame: &Frame) -> Read<Term> {
        self.typed(expr, frame, &Ty::Int)
    }

    pub(crate) fn set(&mut self, expr: &Expr, frame: &Frame) -> Read<Set> {
        match self.value(expr, frame, None)? {
            Value::Set(set) => Ok(set),
            Value::Term(..) => Err(self.refuse(frame, expr, "a value where a set belongs")),
        }
    }

    /// The set `set` as a field or an argument holds it: a function to truth values, on the set
    /// that it is a subset of.
    pub(crate) fn held(
        &mut self,
        set: Set,
        want: Option<&Ty>,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<(Term, Ty)> {
        let given = if let Some(Ty::Subset(base)) = want {
            Some((**base).clone())
        } else {
            None
        };
        let Some(base) = given.or_else(|| set.base()) else {
            return Err(self.refuse(
                frame,
                expr,
                "a set that is no subset of a range of integers",
            ));
        };
        let ty = Ty::Subset(Box::new(base));
        Ok((characteristic(set), ty))
    }
}

/// The function that tells the elements of `set`.
fn characteristic(set: Set) -> Term {
    if let Set::Data(term, _) = set {
        *term
    } else if let Set::If(condition, a, b) = set {
        Term::if_(*condition, characteristic(*a), characteristic(*b))
    } else {
        Term::Characteristic(Box::new(set))
    }
}
