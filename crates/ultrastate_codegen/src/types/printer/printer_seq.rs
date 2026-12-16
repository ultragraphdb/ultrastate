// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, paren, uses};
use crate::{GenError, IntRange, RustType};

/// The refusal of a sequence constructor over another set.
const OVER_ONE_TO_N: &str = "a sequence [i \\in S |-> e] over other than 1..n";

/// A printed sequence: its code, struct, capacity and element type.
type SeqOperand = (String, String, usize, RustType);

impl Printer<'_> {
    /// `<<a, b, ...>>` as a value of the sequence struct `want`: `EMPTY` with each item pushed.
    /// Refused past the struct's capacity.
    pub(crate) fn seq_literal(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        items: &[Expr],
        env: &mut Env,
        want: &RustType,
    ) -> Result<Printed, GenError> {
        let RustType::Seq(name, capacity, element) = want else {
            return Err(GenError::Internal("a sequence type expected".to_owned()));
        };
        if items.len() > *capacity {
            return Err(self.refuse(
                ctx,
                expr,
                &format!(
                    "a sequence of {} elements, past the capacity {capacity} of {name}",
                    items.len()
                ),
            ));
        }
        let mut code = format!("{name}::EMPTY");
        let mut held = (**element).clone();
        self.table.use_seq(name, "EMPTY");
        for item in items {
            let (c, t) = self.ex(ctx, item, env, Some(element))?;
            held = held.merge(&t)?;
            code.push_str(&format!(".push({})", bare(&c)));
            self.table.use_seq(name, "push");
        }
        Ok((code, RustType::Seq(name.clone(), *capacity, Box::new(held))))
    }

    /// A standard operator of `Sequences` on a sequence struct: `Len`, `Append`, `\o`, `Head`
    /// and `Tail`; `None` for any other operator. `want` is the type the context expects.
    pub(crate) fn seq_op(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        op: &str,
        args: &[Expr],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Option<Printed>, GenError> {
        let want = want.filter(|w| matches!(w, RustType::Seq(..)));
        let printed = match op {
            "Len" => {
                let (q, _, capacity, _) = self.seq_operand(ctx, expr, op, args, env, None)?;
                let top = i64::try_from(capacity).unwrap_or(i64::MAX);
                (
                    format!("{}.len()", paren(&q)),
                    RustType::Int(IntRange::new(0, top)),
                )
            }
            "Head" => {
                let (q, name, _, element) = self.seq_operand(ctx, expr, op, args, env, None)?;
                self.table.use_seq(&name, "item");
                (format!("{}.item(1)", paren(&q)), element)
            }
            "Tail" => {
                let (q, name, capacity, element) =
                    self.seq_operand(ctx, expr, op, args, env, want)?;
                self.table.use_seq(&name, "tail");
                let ty = RustType::Seq(name, capacity, Box::new(element));
                (format!("{}.tail()", paren(&q)), ty)
            }
            "Append" => {
                let (q, name, capacity, element) =
                    self.seq_operand(ctx, expr, op, args, env, want)?;
                let (x, xt) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, Some(&element))?;
                self.table.use_seq(&name, "push");
                let ty = RustType::Seq(name, capacity, Box::new(element.merge(&xt)?));
                (format!("{}.push({})", paren(&q), bare(&x)), ty)
            }
            "\\o" | "\\circ" => {
                let (q, name, capacity, element) =
                    self.seq_operand(ctx, expr, op, args, env, want)?;
                let ty = RustType::Seq(name.clone(), capacity, Box::new(element));
                let (r, rt) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, Some(&ty))?;
                if rt.built_name() != ty.built_name() {
                    return Err(self.refuse(ctx, expr, "q \\o r of sequences of other types"));
                }
                let ty = ty.merge(&rt)?;
                self.table.use_seq(&name, "concat");
                (format!("{}.concat({})", paren(&q), bare(&r)), ty)
            }
            _ => return Ok(None),
        };
        Ok(Some(printed))
    }

    /// The first of `args` of the operator `op`, printed with `want`, as a sequence struct.
    fn seq_operand(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        op: &str,
        args: &[Expr],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<SeqOperand, GenError> {
        let (q, ty) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, want)?;
        let RustType::Seq(name, capacity, element) = ty else {
            return Err(self.refuse(
                ctx,
                expr,
                &format!("{op} of other than a sequence BSeq(S, n)"),
            ));
        };
        Ok((q, name, capacity, *element))
    }

    /// `q[i]` for the sequence `q`, printed as `code`, of the struct `name` of `element`s.
    pub(crate) fn seq_app(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        (code, name, element): (&str, &str, RustType),
        args: &[Expr],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let [arg] = args else {
            return Err(self.refuse(ctx, expr, "a sequence applied to more than one argument"));
        };
        let (i, _) = self.ex(ctx, arg, env, None)?;
        self.table.use_seq(name, "item");
        Ok((format!("{}.item({})", paren(code), bare(&i)), element))
    }

    /// `[i \in 1..k |-> e]` as a value of the sequence struct `want`: `from_fn(k, |i| e)`.
    pub(crate) fn seq_function(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: &RustType,
    ) -> Result<Printed, GenError> {
        let (ExprKind::Function { bounds, body }, RustType::Seq(name, capacity, element)) =
            (&expr.kind, want)
        else {
            return Err(GenError::Internal(
                "a sequence function expected".to_owned(),
            ));
        };
        let [bound] = bounds.as_slice() else {
            return Err(self.refuse(ctx, expr, "a function of more than one argument"));
        };
        let slot = self.one_slot(ctx, expr, &bound.pattern)?;
        let ExprKind::Call { def, args, .. } = &bound.set.kind else {
            return Err(self.refuse(ctx, expr, OVER_ONE_TO_N));
        };
        let from_one = matches!(args.first().map(|a| &a.kind), Some(ExprKind::Int(1)));
        if self.is_user(*def) || self.model.module().definition_name(*def) != ".." || !from_one {
            return Err(self.refuse(ctx, expr, OVER_ONE_TO_N));
        }
        let length = self.arg(ctx, &bound.set, args, 1)?;
        let (k, kt) = self.ex(ctx, length, env, None)?;
        let Some(range) = kt.range() else {
            return Err(self.refuse(ctx, expr, "a sequence of other than an integer length"));
        };
        let index = self.bound_name(ctx, env, &bound.set)?;
        env.bind(
            slot,
            index.clone(),
            RustType::Int(IntRange::new(1, range.hi().max(1))),
        );
        let (b, bt) = self.ex(ctx, body, env, Some(element))?;
        self.release(&index);
        let param = if uses(&b, &index) {
            index
        } else {
            "_".to_owned()
        };
        self.table.use_seq(name, "from_fn");
        Ok((
            format!("{name}::from_fn({}, |{param}| {})", bare(&k), bare(&b)),
            RustType::Seq(name.clone(), *capacity, Box::new(element.merge(&bt)?)),
        ))
    }
}
