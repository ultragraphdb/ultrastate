// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Bound, ExceptKey, ExceptUpdate, Expr, ExprKind, Pattern};

use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Term, Ty};

/// The refusal of a value that TypeOK does not foresee.
const OTHER_TYPE: &str = "a value of another type than TypeOK gives the variable";

impl Reader<'_> {
    /// What the function `expr`, of the type `ty`, gives at `indices`, one for each argument in
    /// turn; `expr` itself without any. A function that gives sets has no other form.
    pub(crate) fn at(
        &mut self,
        expr: &Expr,
        frame: &Frame,
        indices: &[Term],
        ty: &Ty,
    ) -> Read<Value> {
        let (Some((index, rest)), Ty::Fun(domain, to)) = (indices.split_first(), ty) else {
            let value = self.value(expr, frame, Some(ty))?;
            return self.of_type(value, ty, expr, frame);
        };
        if let ExprKind::Case { arms, other } = &expr.kind {
            return self.case(
                arms,
                other.as_deref(),
                expr,
                frame,
                &|reader, body, inner| reader.at(body, inner, indices, ty),
            );
        }
        if let ExprKind::Function { bounds, body } = &expr.kind {
            let [
                Bound {
                    pattern: Pattern::Names(slots),
                    set,
                },
            ] = bounds.as_slice()
            else {
                return Err(self.refuse(frame, expr, "a function of more than one argument"));
            };
            let [slot] = slots.as_slice() else {
                return Err(self.refuse(frame, expr, "a function of more than one argument"));
            };
            let own = self.set(set, frame)?;
            if !own.alike(domain) {
                let what = "a function on another set than TypeOK gives the variable";
                return Err(self.refuse(frame, set, what));
            }
            let inner = frame.with(*slot, Value::Term(index.clone(), Ty::Int));
            return self.at(body, &inner, rest, to);
        }
        if let ExprKind::If {
            cond,
            then,
            otherwise,
        } = &expr.kind
        {
            let condition = self.boolean(cond, frame)?;
            let a = self.at(then, frame, indices, ty)?;
            let b = self.at(otherwise, frame, indices, ty)?;
            return self.branches(condition, a, b, expr, frame);
        }
        if let ExprKind::Except { base, updates } = &expr.kind {
            let mut value = self.at(base, frame, indices, ty)?;
            for update in updates {
                value = self.at_updated(value, update, expr, frame, (indices, ty))?;
            }
            return Ok(value);
        }
        let Value::Term(mut term, mut found) = self.value(expr, frame, Some(ty))? else {
            return Err(self.refuse(frame, expr, "a set where a function belongs"));
        };
        if !found.same(ty) {
            return Err(self.refuse(frame, expr, OTHER_TYPE));
        }
        for at in indices {
            let Ty::Fun(_, next) = found else {
                return Err(self.refuse(frame, expr, "an index of what is no function"));
            };
            term = Term::index(term, at.clone());
            found = *next;
        }
        Ok(Value::of(term, found))
    }

    /// `value` if it is of the type `ty`, which TypeOK gives a state variable at its indices.
    fn of_type(&self, value: Value, ty: &Ty, expr: &Expr, frame: &Frame) -> Read<Value> {
        let is_right = match (&value, ty) {
            (Value::Set(set), Ty::SetOf(element)) => set.is_empty() || set.element().same(element),
            (Value::Term(_, found), _) => found.same(ty),
            (Value::Set(_), _) => false,
        };
        if is_right {
            Ok(value)
        } else {
            Err(self.refuse(frame, expr, OTHER_TYPE))
        }
    }

    /// `old`, the value at the indices, after the update `![k1][k2]... = value`. Where the update
    /// has fewer keys than there are indices, its value is a function of the indices left.
    fn at_updated(
        &mut self,
        old: Value,
        update: &ExceptUpdate,
        expr: &Expr,
        frame: &Frame,
        place: (&[Term], &Ty),
    ) -> Read<Value> {
        let (indices, ty) = place;
        let Some((given, left)) = indices.split_at_checked(update.path.len()) else {
            let what = "an EXCEPT that updates a part of a function's value";
            return Err(self.refuse(frame, expr, what));
        };
        let (mut conditions, mut to) = (Vec::new(), ty.clone());
        for (key, index) in update.path.iter().zip(given) {
            let ExceptKey::Apply(args) = key else {
                return Err(self.refuse(frame, expr, "a field where an index belongs"));
            };
            let ([arg], Ty::Fun(_, next)) = (args.as_slice(), to) else {
                return Err(self.refuse(frame, expr, "a function of more than one argument"));
            };
            conditions.push(Term::eq(Ty::Int, index.clone(), self.integer(arg, frame)?));
            to = *next;
        }
        let new = if left.is_empty() {
            let inner = frame.with(update.at, old.clone());
            let new = self.value(&update.value, &inner, Some(&to))?;
            self.of_type(new, &to, &update.value, frame)?
        } else {
            self.at(&update.value, frame, left, &to)?
        };
        self.branches(Term::and(conditions), new, old, expr, frame)
    }
}
