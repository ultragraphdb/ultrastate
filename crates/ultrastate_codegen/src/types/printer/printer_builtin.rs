// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, paren};
use crate::{GenError, RustType};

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
            Builtin::In | Builtin::NotIn => {
                let (x, _) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, None)?;
                let (s, st) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, None)?;
                if !matches!(st, RustType::Bits(_)) {
                    return Err(self.refuse(ctx, expr, "membership in other than a bitset"));
                }
                let test = format!("bit_in({}, {})", bare(&x), bare(&s));
                let code = if *op == Builtin::In {
                    test
                } else {
                    format!("!{test}")
                };
                Ok((code, RustType::Bool))
            }
            Builtin::SubsetEq => {
                let (a, _) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, None)?;
                let (b, _) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, None)?;
                Ok((
                    format!("{} & !{} == 0", paren(&a), paren(&b)),
                    RustType::Bool,
                ))
            }
            Builtin::Cup | Builtin::Cap | Builtin::SetMinus => {
                let (a, at) = self.ex(ctx, self.arg(ctx, expr, args, 0)?, env, None)?;
                let (b, bt) = self.ex(ctx, self.arg(ctx, expr, args, 1)?, env, Some(&at))?;
                if !matches!(at, RustType::Bits(_)) || !matches!(bt, RustType::Bits(_)) {
                    return Err(self.refuse(ctx, expr, "a set operation on other than bitsets"));
                }
                let (a, b) = (paren(&a), paren(&b));
                let code = if *op == Builtin::Cup {
                    format!("{a} | {b}")
                } else if *op == Builtin::Cap {
                    format!("{a} & {b}")
                } else {
                    format!("{a} & !{b}")
                };
                Ok((code, at.merge(&bt)?))
            }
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

    /// `a = b` (`eq`) or `a # b`. A string literal goes right, so the left side fixes the enum
    /// it names a variant of.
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
        let (l, r) = if matches!(first.kind, ExprKind::Str(_)) {
            (second, first)
        } else {
            (first, second)
        };
        let (a, at) = self.ex(ctx, l, env, None)?;
        let (b, _) = self.ex(ctx, r, env, Some(&at))?;
        Ok((format!("{} {sym} {}", paren(&a), paren(&b)), RustType::Bool))
    }
}
