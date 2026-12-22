// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Expr, ExprKind, OpRef};

use super::reader_function::NO_INTEGERS;
use super::{Frame, Read, Reader, Value};
use crate::types::ir::{Set, Term, Ty};

impl Reader<'_> {
    /// What `expr` denotes in `frame`; `want` is the type its place gives it, if one does.
    pub(crate) fn value(&mut self, expr: &Expr, frame: &Frame, want: Option<&Ty>) -> Read<Value> {
        match &expr.kind {
            ExprKind::Bool(value) => Ok(Value::Term(Term::Bool(*value), Ty::Bool)),
            ExprKind::Int(value) => Ok(Value::Term(Term::Int(*value), Ty::Int)),
            ExprKind::Str(text) => self.string(text.as_str(), expr, frame, want),
            ExprKind::Var(_) | ExprKind::Const(_) => self.declared_name(expr, frame),
            ExprKind::Local(local) => {
                let value = frame.get(*local);
                value.ok_or_else(|| self.refuse(frame, expr, "a variable that nothing binds here"))
            }
            ExprKind::Call { def, scope, args } => self.call(*def, scope, args, expr, frame, want),
            ExprKind::Builtin { op, args } => self.builtin(*op, args, expr, frame, want),
            ExprKind::And(items) => {
                let items = self.booleans(items, false, frame)?;
                Ok(Value::Term(Term::and(items), Ty::Bool))
            }
            ExprKind::Or(items) => {
                let items = self.booleans(items, true, frame)?;
                Ok(Value::Term(Term::or(items), Ty::Bool))
            }
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.choice(cond, (then, otherwise), expr, frame, want),
            ExprKind::Case { arms, other } => self.case(
                arms,
                other.as_deref(),
                expr,
                frame,
                &|reader, body, inner| reader.value(body, inner, want),
            ),
            ExprKind::Quant {
                quantifier,
                bounds,
                body,
            } => self.quantified(*quantifier, bounds, body, expr, frame),
            ExprKind::Choose { pattern, set, body } => {
                self.choose(pattern, set.as_deref(), body, expr, frame)
            }
            ExprKind::SetEnum(_)
            | ExprKind::SetFilter { .. }
            | ExprKind::SetMap { .. }
            | ExprKind::RecordSet(_)
            | ExprKind::FuncSet { .. }
            | ExprKind::Product(_) => self.set_of(expr, frame, want),
            ExprKind::Tuple(items) => self.tuple(items, expr, frame, want),
            ExprKind::Record(fields) => self.record(fields, expr, frame, want),
            ExprKind::Function { bounds, body } => self.function(bounds, body, expr, frame, want),
            ExprKind::FuncApp { func, args } => self.applied(func, args, expr, frame),
            ExprKind::Dot { record, field } => self.selected(record, field.as_str(), expr, frame),
            ExprKind::Except { base, updates } => self.except(base, updates, expr, frame, want),
            ExprKind::OpArg(
                OpRef::Def { .. } | OpRef::Param(_) | OpRef::Const(_) | OpRef::Builtin(_),
            )
            | ExprKind::CallParam { .. }
            | ExprKind::CallConst { .. } => {
                Err(self.refuse(frame, expr, "an operator that takes an operator"))
            }
            ExprKind::UnboundedQuant { .. } => {
                Err(self.refuse(frame, expr, "a quantifier without a set"))
            }
            ExprKind::BoxAction { .. }
            | ExprKind::AngleAction { .. }
            | ExprKind::Fairness { .. } => Err(self.refuse(frame, expr, "a temporal formula")),
        }
    }

    /// A state variable or a constant.
    fn declared_name(&mut self, expr: &Expr, frame: &Frame) -> Read<Value> {
        if let ExprKind::Var(id) = &expr.kind
            && let Some((name, ty)) = self.variables.get(id.index()).cloned()
        {
            self.state_reads += 1;
            return Ok(Value::of(Term::Var(name), ty));
        }
        if let ExprKind::Const(id) = &expr.kind
            && let Some((name, ty)) = self.constant(*id).cloned()
        {
            return Ok(Value::Term(Term::Name(name), ty));
        }
        Err(self.refuse(frame, expr, "a variable or a constant without a type"))
    }

    /// `IF condition THEN a ELSE b`; the one that holds alone where the condition is known.
    fn choice(
        &mut self,
        condition: &Expr,
        (a, b): (&Expr, &Expr),
        expr: &Expr,
        frame: &Frame,
        want: Option<&Ty>,
    ) -> Read<Value> {
        let condition = self.boolean(condition, frame)?;
        if let Term::Bool(value) = condition {
            return self.value(if value { a } else { b }, frame, want);
        }
        let a = self.value(a, frame, want)?;
        let b = self.value(b, frame, want)?;
        self.branches(condition, a, b, expr, frame)
    }

    /// An expression that writes a set.
    fn set_of(&mut self, expr: &Expr, frame: &Frame, want: Option<&Ty>) -> Read<Value> {
        if let ExprKind::SetEnum(items) = &expr.kind {
            return self.enumerated(items, expr, frame, want);
        }
        if let ExprKind::SetFilter { bound, pred } = &expr.kind {
            return self.filtered(bound, pred, expr, frame);
        }
        if let ExprKind::SetMap { body, bounds } = &expr.kind {
            return self.image(body, bounds, expr, frame);
        }
        if let ExprKind::FuncSet { domain, range } = &expr.kind {
            let domain = self.set(domain, frame)?;
            let to = self.set(range, frame)?;
            if domain.element() != Ty::Int {
                return Err(self.refuse(frame, expr, NO_INTEGERS));
            }
            return Ok(Value::Set(Set::Functions(Box::new(domain), Box::new(to))));
        }
        if let ExprKind::Product(items) = &expr.kind {
            let sets: Read<Vec<Set>> = items.iter().map(|item| self.set(item, frame)).collect();
            return Ok(Value::Set(Set::Product(sets?)));
        }
        Err(self.refuse(frame, expr, "a set of records that no definition names"))
    }

    /// The string `text`, as an element of the enumeration that `want` names.
    fn string(&self, text: &str, expr: &Expr, frame: &Frame, want: Option<&Ty>) -> Read<Value> {
        let Some(Ty::Enum(name)) = want else {
            return Ok(Value::Term(Term::Str(text.to_owned()), Ty::Str));
        };
        let element = self
            .schema
            .enumeration(name)
            .and_then(|item| item.element(text));
        let element = element.ok_or_else(|| {
            self.refuse(
                frame,
                expr,
                &format!("the string {text:?}, which is not in {name}"),
            )
        })?;
        Ok(Value::Term(Term::name(element), Ty::Enum(name.clone())))
    }

    /// `IF condition THEN a ELSE b`.
    pub(crate) fn branches(
        &mut self,
        condition: Term,
        a: Value,
        b: Value,
        expr: &Expr,
        frame: &Frame,
    ) -> Read<Value> {
        match (a, b) {
            (Value::Set(a), Value::Set(b)) => {
                self.check_same_elements(&a, &b, expr, frame)?;
                Ok(Value::Set(Set::if_(condition, a, b)))
            }
            (Value::Term(a, ty), Value::Term(b, other)) => {
                let ty = self.common(&ty, &other, expr, frame)?;
                Ok(Value::Term(Term::if_(condition, a, b), ty))
            }
            (Value::Set(_), Value::Term(..)) | (Value::Term(..), Value::Set(_)) => {
                Err(self.refuse(frame, expr, "a choice between a set and a value"))
            }
        }
    }

    /// The type of two values of which an expression gives one.
    pub(crate) fn common(&self, a: &Ty, b: &Ty, expr: &Expr, frame: &Frame) -> Read<Ty> {
        if !a.same(b) {
            return Err(self.refuse(frame, expr, "a choice between values of two types"));
        }
        Ok(if *a == Ty::Empty {
            b.clone()
        } else {
            a.clone()
        })
    }

    /// Each of `items` as a truth value, up to the first that is `decisive` and so decides the
    /// connective: after `m.tag = "a"`, false for another message, stands a field it lacks.
    pub(crate) fn booleans(
        &mut self,
        items: &[Expr],
        decisive: bool,
        frame: &Frame,
    ) -> Read<Vec<Term>> {
        let mut read = Vec::new();
        for item in items {
            let term = self.boolean(item, frame)?;
            if term == Term::Bool(decisive) {
                return Ok(vec![term]);
            }
            read.push(term);
        }
        Ok(read)
    }
}
