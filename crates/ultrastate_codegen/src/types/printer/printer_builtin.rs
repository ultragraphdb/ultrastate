// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, paren};
use crate::{GenError, RustType, SetElement};

impl Printer<'_> {
    /// An operator TLA+ defines itself: equality, the boolean connectives, membership, and the
    /// set operations on bitsets.
    pub(crate) fn builtin(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Builtin { op, args } = &expr.kind else {
            return Err(GenError::Internal("a builtin expected".to_owned()));
        };
        match op {
            Builtin::Eq | Builtin::Neq => self.equality(ctx, expr, *op == Builtin::Eq, args, env),
            Builtin::Not => {
                let (a, _) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, None)?;
                Ok((format!("!{}", paren(&a)), RustType::Bool))
            }
            Builtin::Implies => {
                let (a, _) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, None)?;
                let (b, _) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, None)?;
                Ok((format!("!{} || {}", paren(&a), paren(&b)), RustType::Bool))
            }
            Builtin::In
            | Builtin::NotIn
            | Builtin::SubsetEq
            | Builtin::Cup
            | Builtin::Cap
            | Builtin::SetMinus => self.set_op(ctx, expr, *op, args, env),
            Builtin::Boolean
            | Builtin::String
            | Builtin::And
            | Builtin::Or
            | Builtin::Equiv
            | Builtin::Powerset
            | Builtin::Union
            | Builtin::Domain
            | Builtin::Prime
            | Builtin::Unchanged
            | Builtin::Enabled
            | Builtin::Always
            | Builtin::Eventually
            | Builtin::LeadsTo
            | Builtin::PlusArrow
            | Builtin::Cdot => Err(self.refuse(ctx, expr, &format!("the operator {op:?}"))),
        }
    }

    /// Membership, inclusion and the set operations, on bitsets and bitset structs.
    fn set_op(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        op: Builtin,
        args: &[Expr],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let member = op == Builtin::In || op == Builtin::NotIn;
        let (first, second) = (self.arg(ctx, expr, args, 0)?, self.arg(ctx, expr, args, 1)?);
        if member && matches!(&first.kind, ExprKind::Tuple(items) if items.len() > 1) {
            let (s, st) = self.ex(ctx, second, env, None)?;
            let RustType::Subset(name, _) = &st else {
                return Err(self.refuse(ctx, expr, "membership of a tuple in other than a set"));
            };
            self.check_whole(ctx, second, &st, "membership in")?;
            return self.subset_member(ctx, (first, &s), op == Builtin::In, env, name);
        }
        let (a, at) = self.ex(ctx, first, env, None)?;
        if let (RustType::Subset(name, _), false) = (&at, member) {
            return self.subset_op(ctx, (expr, op), (first, &a, &at), second, env, name);
        }
        let (b, bt) = self.ex(ctx, second, env, None)?;
        if let (RustType::Subset(name, _), true) = (&bt, member) {
            if self.table.set_element(name)? != &SetElement::Union(at.compute_type()?) {
                return Err(self.refuse(ctx, expr, &format!("membership of {at:?} in {name}")));
            }
            self.check_whole(ctx, second, &bt, "membership in")?;
            let test = format!("{}.contains({})", paren(&b), bare(&a));
            let code = if op == Builtin::In {
                test
            } else {
                format!("!{test}")
            };
            return Ok((code, RustType::Bool));
        }
        if member {
            if !matches!(bt, RustType::Bits(_)) {
                return Err(self.refuse(ctx, expr, "membership in other than a bitset"));
            }
            let test = format!("bit_in({}, {})", bare(&a), bare(&b));
            let code = if op == Builtin::In {
                test
            } else {
                format!("!{test}")
            };
            return Ok((code, RustType::Bool));
        }
        if !matches!(at, RustType::Bits(_)) || !matches!(bt, RustType::Bits(_)) {
            return Err(self.refuse(ctx, expr, "a set operation on other than bitsets"));
        }
        let (a, b) = (paren(&a), paren(&b));
        if op == Builtin::SubsetEq {
            return Ok((format!("{a} & !{b} == 0"), RustType::Bool));
        }
        let code = if op == Builtin::Cup {
            format!("{a} | {b}")
        } else if op == Builtin::Cap {
            format!("{a} & {b}")
        } else {
            format!("{a} & !{b}")
        };
        // An intersection and a difference hold elements of `a` alone.
        let ty = if op == Builtin::Cup {
            at.merge(&bt)?
        } else {
            at
        };
        Ok((code, ty))
    }

    /// `a = b` (`eq`) or `a # b`. A string or sequence literal goes right, so the left side fixes
    /// the enum it names a variant of or the sequence struct it builds. When the left side
    /// cannot be printed without the type the right side fixes, as a call of an operator whose
    /// result is a sequence literal, the sides are swapped.
    fn equality(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        eq: bool,
        args: &[Expr],
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let sym = if eq { "==" } else { "!=" };
        let (first, second) = (self.arg(ctx, expr, args, 0)?, self.arg(ctx, expr, args, 1)?);
        let (l, r) = if matches!(first.kind, ExprKind::Str(_) | ExprKind::Tuple(_)) {
            (second, first)
        } else {
            (first, second)
        };
        let saved = (
            self.checkpoint(),
            self.used.clone(),
            env.cur,
            env.variant.clone(),
            env.fields.clone(),
        );
        let (a, b) = match self.sides(ctx, l, r, env) {
            Ok(sides) => sides,
            Err(error) => {
                let checkpoint;
                (checkpoint, self.used, env.cur, env.variant, env.fields) = saved;
                self.rollback(checkpoint);
                self.sides(ctx, r, l, env).map_err(|_| error)?
            }
        };
        Ok((format!("{} {sym} {}", paren(&a), paren(&b)), RustType::Bool))
    }

    /// `fixing` printed, and `fixed` printed for the type of `fixing`.
    fn sides(
        &mut self,
        ctx: DefId,
        fixing: &Expr,
        fixed: &Expr,
        env: &mut Env,
    ) -> Result<(String, String), GenError> {
        let (a, at) = self.ex(ctx, fixing, env, None)?;
        let (b, bt) = self.ex(ctx, fixed, env, Some(&at))?;
        self.check_whole(ctx, fixing, &at, "a comparison of")?;
        self.check_whole(ctx, fixed, &bt, "a comparison of")?;
        Ok((a, b))
    }
}
