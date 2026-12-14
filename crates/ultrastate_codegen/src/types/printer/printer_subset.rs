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
    /// A set written out as a value of the bitset struct `name`: `EMPTY`, then `with` each
    /// element.
    pub(super) fn subset_literal(
        &mut self,
        ctx: DefId,
        items: &[Expr],
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let code = self.with_items(ctx, &format!("{name}::EMPTY"), items, env, name)?;
        Ok((code, RustType::Subset(name.to_owned())))
    }

    /// `set` with each of `items` added, `set` a value of the bitset struct `name`.
    fn with_items(
        &mut self,
        ctx: DefId,
        set: &str,
        items: &[Expr],
        env: &mut Env,
        name: &str,
    ) -> Result<String, GenError> {
        let mut code = set.to_owned();
        for item in items {
            let x = self.set_item(ctx, item, env, name)?;
            self.table.use_set_op(name, "with");
            code = format!("{code}.with({x})");
        }
        Ok(code)
    }

    /// `item` printed as an element of the bitset struct `name`: a value of its union, or a
    /// tuple written out whose items are integers.
    pub(super) fn set_item(
        &mut self,
        ctx: DefId,
        item: &Expr,
        env: &mut Env,
        name: &str,
    ) -> Result<String, GenError> {
        match self.table.set_element(name)?.clone() {
            SetElement::Union(union) => {
                let want = RustType::Union(union);
                let (code, ty) = self.ex(ctx, item, env, Some(&want))?;
                if ty != want {
                    return Err(self.refuse(ctx, item, &format!("an element of {name} of {ty:?}")));
                }
                Ok(bare(&code))
            }
            SetElement::Tuple(ranges) => {
                let ExprKind::Tuple(parts) = &item.kind else {
                    return Err(self.refuse(ctx, item, "a tuple other than one written out"));
                };
                if parts.len() != ranges.len() {
                    return Err(self.refuse(ctx, item, "a tuple of other than the set's arity"));
                }
                let mut printed = Vec::new();
                for part in parts {
                    let (code, ty) = self.ex(ctx, part, env, None)?;
                    if ty.range().is_none() {
                        return Err(self.refuse(
                            ctx,
                            part,
                            "an item of a tuple other than an integer",
                        ));
                    }
                    printed.push(bare(&code));
                }
                Ok(format!("({})", printed.join(", ")))
            }
        }
    }

    /// `x \in s` or `x \notin s` (`member`), `s` a value of the bitset struct `name`, through
    /// `contains`.
    pub(super) fn subset_member(
        &mut self,
        ctx: DefId,
        (x, s): (&Expr, &str),
        member: bool,
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let x = self.set_item(ctx, x, env, name)?;
        let test = format!("{}.contains({x})", paren(s));
        let code = if member { test } else { format!("!{test}") };
        Ok((code, RustType::Bool))
    }

    /// `a \subseteq b`, `a \cup b`, `a \cap b` or `a \ b` (`op`), `a` the value `left` of the
    /// bitset struct `name`. `a \cup {x, ...}` adds the elements with `with`.
    pub(super) fn subset_op(
        &mut self,
        ctx: DefId,
        (expr, op): (&Expr, Builtin),
        (left, right): (&str, &Expr),
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let set = RustType::Subset(name.to_owned());
        if let (Builtin::Cup, ExprKind::SetEnum(items)) = (op, &right.kind) {
            let code = self.with_items(ctx, &paren(left), items, env, name)?;
            return Ok((code, set));
        }
        let (b, bt) = self.ex(ctx, right, env, Some(&set))?;
        if bt != set {
            return Err(self.refuse(ctx, expr, &format!("a set operation of {name} and {bt:?}")));
        }
        let method = match op {
            Builtin::SubsetEq => "is_subset",
            Builtin::Cup => "union",
            Builtin::Cap => "intersection",
            Builtin::SetMinus => "difference",
            Builtin::In
            | Builtin::NotIn
            | Builtin::Eq
            | Builtin::Neq
            | Builtin::Not
            | Builtin::Implies
            | Builtin::Boolean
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
            | Builtin::Cdot => {
                return Err(GenError::Internal(format!("{op:?} is not a set operation")));
            }
        };
        self.table.use_set_op(name, method);
        let code = format!("{}.{method}({})", paren(left), bare(&b));
        let ty = if op == Builtin::SubsetEq {
            RustType::Bool
        } else {
            set
        };
        Ok((code, ty))
    }
}
