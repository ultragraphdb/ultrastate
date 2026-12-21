// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, Expr};

use super::{Frame, Read, Reader, Value};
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
            (Builtin::And, [a, b]) => truth(Term::and(vec![
                self.boolean(a, frame)?,
                self.boolean(b, frame)?,
            ])),
            (Builtin::Or, [a, b]) => truth(Term::or(vec![
                self.boolean(a, frame)?,
                self.boolean(b, frame)?,
            ])),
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
                truth(included(a, b))
            }
            (Builtin::Cup, [a, b]) => {
                let (a, b) = (self.operand(a, frame, want)?, self.operand(b, frame, want)?);
                Ok(Value::Set(Set::union(a, b)))
            }
            (Builtin::Cap, [a, b]) => {
                let (a, b) = (self.set(a, frame)?, self.set(b, frame)?);
                Ok(Value::Set(Set::Intersection(Box::new(a), Box::new(b))))
            }
            (Builtin::SetMinus, [a, b]) => {
                let (a, b) = (self.set(a, frame)?, self.set(b, frame)?);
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
        if let (Set::Values(values, Ty::Str), Ty::Enum(name)) = (&set, &ty) {
            let values: Option<Vec<Term>> = values
                .iter()
                .map(|value| self.enumerated_as(value, name))
                .collect();
            let values = values
                .ok_or_else(|| self.refuse(frame, a, &format!("a string that is not in {name}")))?;
            return Ok(Term::is_in(term, Set::Values(values, ty)));
        }
        if let Set::Subsets(base) = &set
            && let Ty::Subset(own) = &ty
        {
            return Ok(included(
                Set::Data(Box::new(term), own.clone()),
                (**base).clone(),
            ));
        }
        Ok(Term::is_in(term, set))
    }

    /// The string `value` as an element of the enumeration `name`.
    fn enumerated_as(&self, value: &Term, name: &str) -> Option<Term> {
        let Term::Str(text) = value else {
            return None;
        };
        self.schema.enumeration(name)?.element(text).map(Term::name)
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
                if ty == other || (ty.same(&other) && other != Ty::Str) {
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
