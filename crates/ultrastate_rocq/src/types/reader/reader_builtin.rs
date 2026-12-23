// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, Expr};

use super::{Frame, Read, Reader, Value};
use crate::RocqError;
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// An operator that TLA+ defines itself, applied.
    pub(crate) fn builtin(
        &mut self,
        op: Builtin,
        args: &[Expr],
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let truth = |term| Ok(Value::Term(term, Ty::Bool));
        match (op, args) {
            (Builtin::Boolean, []) => Ok(Value::Set(Set::Booleans)),
            (Builtin::Eq, [a, b]) => truth(self.equal(a, b, expr, frame)?),
            (Builtin::Neq, [a, b]) => truth(Term::not(self.equal(a, b, expr, frame)?)),
            (Builtin::Not, [a]) => truth(Term::not(self.boolean(a, frame)?)),
            (Builtin::And, _) => truth(Term::and(self.booleans(args, false, frame)?)),
            (Builtin::Or, _) => truth(Term::or(self.booleans(args, true, frame)?)),
            (Builtin::Implies, [a, b]) => {
                let premise = self.boolean(a, frame)?;
                if premise == Term::Bool(false) {
                    return truth(Term::Bool(true));
                }
                truth(Term::implies(premise, self.boolean(b, frame)?))
            }
            (Builtin::Equiv, [a, b]) => {
                let (a, b) = (self.boolean(a, frame)?, self.boolean(b, frame)?);
                truth(Term::eq(Ty::Bool, a, b))
            }
            (Builtin::In, [a, set]) => truth(self.member(a, set, frame)?),
            (Builtin::NotIn, [a, set]) => truth(Term::not(self.member(a, set, frame)?)),
            (Builtin::SubsetEq, [a, b]) => {
                let (a, b) = (self.set(a, frame)?, self.set(b, frame)?);
                truth(self.subset(a, b, expr, frame)?)
            }
            (Builtin::Cup, [a, b]) => {
                let (a, b) = (self.operand(a, frame, want)?, self.operand(b, frame, want)?);
                self.check_same_elements(&a, &b, expr, frame)?;
                Ok(Value::Set(Set::union(a, b)))
            }
            (Builtin::Cap, [a, b]) => {
                let (a, b) = (self.set(a, frame)?, self.set(b, frame)?);
                let b = self.set_of_type(b, &a.element(), expr, frame)?;
                Ok(Value::Set(Set::Intersection(Box::new(a), Box::new(b))))
            }
            (Builtin::SetMinus, [a, b]) => {
                let (a, b) = (self.set(a, frame)?, self.set(b, frame)?);
                let b = self.set_of_type(b, &a.element(), expr, frame)?;
                Ok(Value::Set(Set::Minus(Box::new(a), Box::new(b))))
            }
            (Builtin::Powerset, [a]) => Ok(Value::Set(Set::Subsets(Box::new(self.set(a, frame)?)))),
            (Builtin::Prime | Builtin::Unchanged | Builtin::Enabled | Builtin::Cdot, _) => {
                Err(self.refuse(
                    frame,
                    expr,
                    "a primed variable outside the updates of Next's action",
                ))
            }
            (Builtin::Always | Builtin::Eventually | Builtin::LeadsTo | Builtin::PlusArrow, _) => {
                Err(self.refuse(frame, expr, "a temporal formula"))
            }
            _ => Err(self.refuse(frame, expr, &format!("the operator {op:?}"))),
        }
    }

    /// An operand of `\cup`, a tuple in it read as an element of the type the place wants.
    fn operand(&mut self, expr: &Expr, frame: &Frame, want: Option<&Ty>) -> Read<Set> {
        match self.value(expr, frame, want)? {
            Value::Set(set) => Ok(set),
            Value::Term(..) => Err(self.refuse(frame, expr, "a value where a set belongs")),
        }
    }

    /// `a \in set`.
    fn member(&mut self, a: &Expr, set: &Expr, frame: &Frame) -> Read<Term> {
        let set = self.set(set, frame)?;
        let element = set.element();
        let element = if element == Ty::Str {
            None
        } else {
            Some(element)
        };
        let (term, ty) = self.term(a, frame, element.as_ref())?;
        if let Set::Subsets(base) = &set
            && let Ty::Subset(own) = &ty
        {
            let held = Set::Data(Box::new(term), own.clone());
            return self.subset(held, (**base).clone(), a, frame);
        }
        Ok(Term::is_in(term, self.set_of_type(set, &ty, a, frame)?))
    }

    /// The elements of `set` that are of the type `ty`, as a set of that type: strings of
    /// another enumeration are elements of the one that `ty` names.
    fn set_of_type(&self, set: Set, ty: &Ty, expr: &Expr, frame: &Frame) -> Read<Set> {
        if set.is_empty() || *ty == Ty::Empty || set.element().fits(ty) {
            return Ok(set);
        }
        let known = if let Ty::Enum(name) = ty {
            self.schema.enumeration(name)
        } else {
            None
        };
        if let (Set::Values(values, Ty::Str), Some(known)) = (&set, known) {
            let mut found = Vec::new();
            for value in values {
                let text = if let Term::Str(text) = value {
                    text
                } else {
                    ""
                };
                let element = known.element(text).ok_or_else(|| {
                    let what = format!("a string that is not in {}", known.name);
                    self.refuse(frame, expr, &what)
                })?;
                found.push(Term::name(element));
            }
            return Ok(Set::Values(found, ty.clone()));
        }
        if let (Set::Enum(other), Some(known)) = (&set, known) {
            let other = self.schema.enumeration(other);
            let strings = other.iter().flat_map(|other| &other.elements);
            let found = strings.filter_map(|(text, _)| known.element(text).map(Term::name));
            return Ok(Set::Values(found.collect(), ty.clone()));
        }
        Err(self.refuse_types(&set.element(), ty, expr, frame))
    }

    /// The refusal of elements of the types `a` and `b` in one place.
    fn refuse_types(&self, a: &Ty, b: &Ty, expr: &Expr, frame: &Frame) -> RocqError {
        let what = format!("sets of elements of two types: {a:?} and {b:?}");
        self.refuse(frame, expr, &what)
    }

    /// Refuses the sets `a` and `b` where their elements are of two types.
    pub(crate) fn check_same_elements(
        &self,
        a: &Set,
        b: &Set,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<()> {
        let (x, y) = (a.element(), b.element());
        if a.is_empty() || b.is_empty() || x.same(&y) {
            Ok(())
        } else {
            Err(self.refuse_types(&x, &y, expr, frame))
        }
    }

    /// `a \subseteq b`.
    fn subset(&self, a: Set, b: Set, expr: &Expr, frame: &Frame) -> Read<Term> {
        if a.is_empty() {
            return Ok(Term::Bool(true));
        }
        let (a, b) = if a.element() == Ty::Str {
            (self.set_of_type(a, &b.element(), expr, frame)?, b)
        } else {
            let ty = a.element();
            (a, self.set_of_type(b, &ty, expr, frame)?)
        };
        Ok(included(a, b))
    }

    /// `a = b`, of values or of sets.
    fn equal(&mut self, a: &Expr, b: &Expr, expr: &Expr, frame: &Frame) -> Read<Term> {
        let first = self.value(a, frame, None)?;
        let want = if let Value::Term(_, ty) = &first {
            Some(ty.clone())
        } else {
            None
        };
        let second = self.value(b, frame, want.as_ref())?;
        match (first, second) {
            (Value::Term(x, ty), Value::Term(y, other)) => {
                if ty.same(&other) {
                    let of = if ty == Ty::Empty { other } else { ty };
                    return Ok(Term::eq(of, x, y));
                }
                if ty == Ty::Str {
                    let known = self.typed(a, frame, &other)?;
                    return Ok(Term::eq(other, known, y));
                }
                Err(self.refuse(
                    frame,
                    expr,
                    &format!("an equation of two types: {ty:?} and {other:?}"),
                ))
            }
            (Value::Set(x), Value::Set(y)) if y.is_empty() => Ok(self.is_empty(x)),
            (Value::Set(x), Value::Set(y)) => {
                self.check_same_elements(&x, &y, expr, frame)?;
                let back = included(y.clone(), x.clone());
                Ok(Term::and(vec![included(x, y), back]))
            }
            (Value::Set(_), Value::Term(..)) | (Value::Term(..), Value::Set(_)) => {
                Err(self.refuse(frame, expr, "an equation of a set and a value"))
            }
        }
    }
}

/// `a \subseteq b`.
fn included(a: Set, b: Set) -> Term {
    Term::Subset(Box::new(a), Box::new(b))
}
