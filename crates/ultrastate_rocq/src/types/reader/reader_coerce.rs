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

    /// Refuses the set `set`, written at `expr`, where its elements hold sets of something else
    /// than integers.
    pub(crate) fn check_elements(&self, set: &Set, expr: &Expr, frame: &Frame) -> Read<()> {
        if has_other_subset(&set.element()) {
            let what = "a subset of something else than integers";
            return Err(self.refuse(frame, expr, what));
        }
        Ok(())
    }

    /// A set of integers that `set` is a subset of, if one is known: a variable is in the set it
    /// is bound over, a field in its domain.
    pub(crate) fn base(&self, set: &Set) -> Option<Set> {
        set.base(&|value, base| {
            let domain = if let Term::Name(name) = value {
                self.names.domain(name)
            } else if let Term::Field(projection, _) = value {
                self.schema.domain(projection)
            } else {
                None
            };
            domain.is_some_and(|domain| domain.alike(base))
        })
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
        let Some(base) = given.or_else(|| self.base(&set)) else {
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

/// Whether the type `ty` holds a set of something else than integers, for which there is no
/// function to truth values.
fn has_other_subset(ty: &Ty) -> bool {
    match ty {
        Ty::Subset(base) => base.element() != Ty::Int,
        Ty::Fun(_, inner) | Ty::Seq(inner) | Ty::Table(inner) | Ty::SetOf(inner) => {
            has_other_subset(inner)
        }
        Ty::Tuple(types) => types.iter().any(has_other_subset),
        Ty::Int
        | Ty::Bool
        | Ty::Str
        | Ty::Enum(_)
        | Ty::Record(_)
        | Ty::Union(_)
        | Ty::Out
        | Ty::Empty => false,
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
