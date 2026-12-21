// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::const_value::ConstValue;
use crate::types::env::Env;
use crate::utils::code::{bare, branch_body, paren};
use crate::utils::names::upper;
use crate::{GenError, IntRange, RustType, SetDomain};

impl Printer<'_> {
    /// Rust for `expr`, written in the definition `ctx`, and its type; `want` is the type the
    /// context expects. A value of another union than the one `want` names is converted to it
    /// by [`Printer::as_union`].
    pub(crate) fn ex(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let groups = self.in_body(ctx, expr);
        if !groups.is_empty() {
            return self.let_in(ctx, expr, (&groups, None), env, want);
        }
        let (code, ty) = self.kind(ctx, expr, env, want)?;
        match (want, ty) {
            (Some(RustType::Union(to, _)), RustType::Union(from, wider)) if *to != from => {
                self.as_union(ctx, expr, env, (code, &from, wider), to)
            }
            (_, ty) => Ok((code, ty)),
        }
    }

    /// [`Printer::ex`] for each kind of expression.
    fn kind(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        match &expr.kind {
            ExprKind::Bool(value) => Ok((value.to_string(), RustType::Bool)),
            ExprKind::Int(value) => self.int_literal(ctx, expr, *value),
            ExprKind::Str(text) => self.str_lit(ctx, expr, text.as_str(), want),
            ExprKind::Const(_) => self.constant(ctx, expr),
            ExprKind::Local(local) if env.tuple(local).is_some() => {
                Err(self.refuse(ctx, expr, "a bound tuple other than in x[i]"))
            }
            ExprKind::Local(local) => env.local(local),
            ExprKind::Var(var) => match env.vars.get(&var.index()) {
                Some(read) => Ok(read.clone()),
                None => Err(self.refuse(ctx, expr, refused(&expr.kind))),
            },
            ExprKind::Call { .. } => self.call(ctx, expr, env, want),
            ExprKind::Builtin { .. } => self.builtin(ctx, expr, env),
            ExprKind::And(items) => self.junction(ctx, items, env, true),
            ExprKind::Or(items) => self.junction(ctx, items, env, false),
            ExprKind::If { .. } => self.if_then_else(ctx, expr, env, want),
            ExprKind::Case { .. } => self.case(ctx, expr, env, want),
            ExprKind::Quant { .. } => self.quantifier(ctx, expr, env),
            ExprKind::Choose { .. } => self.choose(ctx, expr, env),
            ExprKind::SetEnum(items) => self.set_enum(ctx, expr, items, env, want),
            ExprKind::SetFilter { .. } => self.set_filter(ctx, expr, env),
            ExprKind::SetMap { .. } => self.set_map(ctx, expr, env, want),
            ExprKind::Tuple(items) => self.tuple(ctx, expr, items, env, want),
            ExprKind::Record(fields) => self.record(ctx, fields, env),
            ExprKind::Function { .. } => match want.filter(|w| matches!(w, RustType::Seq(..))) {
                Some(seq) => self.seq_function(ctx, expr, env, seq),
                None => self.function(ctx, expr, env, want),
            },
            ExprKind::FuncApp { .. } => self.func_app(ctx, expr, env),
            ExprKind::Dot { .. } => self.dot(ctx, expr, env),
            ExprKind::Except { .. } => self.except(ctx, expr, env),
            ExprKind::CallParam { .. }
            | ExprKind::CallConst { .. }
            | ExprKind::OpArg(_)
            | ExprKind::UnboundedQuant { .. }
            | ExprKind::RecordSet(_)
            | ExprKind::FuncSet { .. }
            | ExprKind::Product(_)
            | ExprKind::BoxAction { .. }
            | ExprKind::AngleAction { .. }
            | ExprKind::Fairness { .. } => Err(self.refuse(ctx, expr, refused(&expr.kind))),
        }
    }

    /// An integer literal.
    fn int_literal(&self, ctx: DefId, expr: &Expr, value: i64) -> Result<Printed, GenError> {
        let range = IntRange::point(value);
        let storage = self.table.storage();
        if !storage.computes(&range) {
            return Err(GenError::Range {
                what: format!("the literal {value}, outside {}", storage.compute()),
                location: Some(self.at(ctx, expr)),
            });
        }
        Ok((value.to_string(), RustType::Int(range)))
    }

    /// A constant of the model: an integer by its `pub const`, a boolean folded to its value.
    fn constant(&self, ctx: DefId, expr: &Expr) -> Result<Printed, GenError> {
        let ExprKind::Const(id) = &expr.kind else {
            return Err(GenError::Internal("a constant expected".to_owned()));
        };
        let declared = self.spec().constants.get(id.index());
        let name = declared.map(|c| upper(c.name.as_str())).unwrap_or_default();
        match self.consts.iter().find(|c| c.name == name).map(|c| c.value) {
            Some(ConstValue::Bool(value)) => Ok((value.to_string(), RustType::Bool)),
            Some(ConstValue::Int(value)) => Ok((name, RustType::Int(IntRange::point(value)))),
            None => Err(self.refuse(ctx, expr, "a constant without an integer or boolean value")),
        }
    }

    /// A conjunction (`and`) or disjunction: each part as an operand, a part equal to the unit
    /// dropped, and the whole folded to the zero when a part is the zero.
    fn junction(
        &mut self,
        ctx: DefId,
        items: &[Expr],
        env: &mut Env,
        and: bool,
    ) -> Result<Printed, GenError> {
        let (unit, zero, op) = if and {
            ("true", "false", " && ")
        } else {
            ("false", "true", " || ")
        };
        let mut parts = Vec::new();
        for item in items {
            let part = paren(&self.ex(ctx, item, env, None)?.0);
            if part != unit {
                parts.push(part);
            }
        }
        if parts.iter().any(|p| p == zero) {
            return Ok((zero.to_owned(), RustType::Bool));
        }
        if parts.is_empty() {
            Ok((unit.to_owned(), RustType::Bool))
        } else {
            Ok((parts.join(op), RustType::Bool))
        }
    }

    /// `IF c THEN t ELSE o`, whose type joins both branches'. The THEN takes the type the
    /// context expects, and the ELSE that type or else the THEN's. Where the context expects
    /// none and that fails, as for a THEN that is a sequence literal of two elements, both take
    /// the type the ELSE has alone, as if the context expected it.
    /// A condition the model's constants decide leaves the branch taken alone.
    fn if_then_else(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let ExprKind::If {
            cond,
            then,
            otherwise,
        } = &expr.kind
        else {
            return Err(GenError::Internal("an IF expected".to_owned()));
        };
        let (c, _) = self.ex(ctx, cond, env, None)?;
        if let Ok(holds) = bare(&c).parse::<bool>() {
            let taken = if holds { then } else { otherwise };
            return self.branch(ctx, taken, Some((cond, holds)), env, want);
        }
        let saved = self.snapshot(env);
        let both = match self.branches(ctx, (cond, then, otherwise), env, want) {
            Err(first) if want.is_none() => {
                self.restore(&saved, env);
                let alone = self.ex(ctx, otherwise, env, None);
                self.restore(&saved, env);
                match alone {
                    Ok((_, ot)) if ot.is_fixed() => {
                        self.branches(ctx, (cond, then, otherwise), env, Some(&ot))?
                    }
                    _ => return Err(first),
                }
            }
            both => both?,
        };
        let ((t, _), (o, _), ty) = both;
        let (t, o) = (branch_body(&t), branch_body(&o));
        let code = format!("if {} {{ {t} }} else {{ {o} }}", bare(&c));
        Ok((code, ty))
    }

    /// The branches `then` and `otherwise` of an `IF` on `cond` and their joint type: the THEN takes
    /// `want`, the ELSE `want` or else the THEN's type.
    fn branches(
        &mut self,
        ctx: DefId,
        (cond, then, otherwise): (&Expr, &Expr, &Expr),
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<(Printed, Printed, RustType), GenError> {
        let (t, tt) = self.branch(ctx, then, Some((cond, true)), env, want)?;
        let joint = want.or(Some(&tt));
        let (o, ot) = self.branch(ctx, otherwise, Some((cond, false)), env, joint)?;
        let ty = tt.merge(&ot)?;
        Ok(((t, tt), (o, ot), ty))
    }

    /// A sequence: of the sequence struct `want`, or else of at most one element, as an
    /// `Option`.
    fn tuple(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        items: &[Expr],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        if let Some(seq) = want.filter(|w| matches!(w, RustType::Seq(..))) {
            return self.seq_literal(ctx, expr, items, env, seq);
        }
        match items {
            [] => Ok((
                "None".to_owned(),
                RustType::Opt(Box::new(RustType::Unknown)),
            )),
            [one] => {
                let inner = match want {
                    Some(RustType::Opt(inner)) if **inner != RustType::Unknown => Some(&**inner),
                    _ => None,
                };
                let (c, t) = self.ex(ctx, one, env, inner)?;
                Ok((format!("Some({})", t.store(&c)), RustType::Opt(Box::new(t))))
            }
            [_, _, ..] => Err(self.refuse(
                ctx,
                expr,
                &format!(
                    "a sequence of more than one element in {}, where no BSeq(S, n) is expected",
                    self.spec().def(ctx).name
                ),
            )),
        }
    }

    /// A set of integers written out, as a bitset whose elements take the values the items may.
    /// Each must lie in `0..64`: bit `x` holds the value `x`. Where `want` is a bitset struct,
    /// the set is that struct's, built from `EMPTY` with `with`.
    fn set_enum(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        items: &[Expr],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        if let Some(RustType::Subset(name, _)) = want {
            return self.subset_literal(ctx, items, env, name);
        }
        if items.is_empty() {
            return Ok(("0".to_owned(), RustType::Bits(SetDomain::EMPTY)));
        }
        let mut domain = SetDomain::EMPTY;
        let mut parts = Vec::new();
        for item in items {
            let (code, item_ty) = self.ex(ctx, item, env, None)?;
            let Some(range) = item_ty.range() else {
                return Err(self.refuse(ctx, expr, "a set of other than integers"));
            };
            domain = domain.join(&self.table.note_set(range, &self.at(ctx, item))?);
            parts.push(format!("bit({})", bare(&code)));
        }
        Ok((parts.join(" | "), RustType::Bits(domain)))
    }
}

/// What the printer calls a construct it does not translate.
fn refused(kind: &ExprKind) -> &'static str {
    match kind {
        ExprKind::Var(_) => "a state variable",
        ExprKind::CallParam { .. } => "an operator parameter applied",
        ExprKind::CallConst { .. } => "a constant operator applied",
        ExprKind::OpArg(_) => "an operator passed as an argument",
        ExprKind::UnboundedQuant { .. } => "an unbounded quantifier",
        ExprKind::RecordSet(_) => "a set of records as a value",
        ExprKind::FuncSet { .. } => "a set of functions as a value",
        ExprKind::Product(_) => "a Cartesian product",
        ExprKind::BoxAction { .. } | ExprKind::AngleAction { .. } => "an action",
        ExprKind::Fairness { .. } => "a fairness condition",
        ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_)
        | ExprKind::Call { .. }
        | ExprKind::Builtin { .. }
        | ExprKind::And(_)
        | ExprKind::Or(_)
        | ExprKind::If { .. }
        | ExprKind::Case { .. }
        | ExprKind::Quant { .. }
        | ExprKind::Choose { .. }
        | ExprKind::SetEnum(_)
        | ExprKind::SetFilter { .. }
        | ExprKind::SetMap { .. }
        | ExprKind::Tuple(_)
        | ExprKind::Record(_)
        | ExprKind::Function { .. }
        | ExprKind::FuncApp { .. }
        | ExprKind::Dot { .. }
        | ExprKind::Except { .. } => "an expression",
    }
}
