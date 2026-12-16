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
        self.with_items(ctx, (&format!("{name}::EMPTY"), false), items, env, name)
    }

    /// `set` with each of `items` added, `set` a value of the bitset struct `name` that may
    /// lack an element when `partial`.
    fn with_items(
        &mut self,
        ctx: DefId,
        (set, mut partial): (&str, bool),
        items: &[Expr],
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let mut code = set.to_owned();
        for item in items {
            let (x, inside) = self.set_item(ctx, item, env, name)?;
            partial |= !inside;
            self.table.note_with(name, inside);
            code = format!("{code}.with({x})");
        }
        Ok((code, RustType::Subset(name.to_owned(), partial)))
    }

    /// `item` printed as an element of the bitset struct `name`: a value of its union, or a
    /// tuple written out whose items are integers; and whether every value it may take is one of
    /// the struct's elements.
    pub(super) fn set_item(
        &mut self,
        ctx: DefId,
        item: &Expr,
        env: &mut Env,
        name: &str,
    ) -> Result<(String, bool), GenError> {
        match self.table.set_element(name)?.clone() {
            SetElement::Union(union) => {
                let want = RustType::union(&union);
                let (code, ty) = self.ex(ctx, item, env, Some(&want))?;
                if ty.declared() != want {
                    return Err(self.refuse(ctx, item, &format!("an element of {name} of {ty:?}")));
                }
                Ok((bare(&code), ty == want))
            }
            SetElement::Tuple(ranges) => {
                let ExprKind::Tuple(parts) = &item.kind else {
                    return Err(self.refuse(ctx, item, "a tuple other than one written out"));
                };
                if parts.len() != ranges.len() {
                    return Err(self.refuse(ctx, item, "a tuple of other than the set's arity"));
                }
                let mut printed = Vec::new();
                let mut inside = true;
                for (part, values) in parts.iter().zip(&ranges) {
                    let (code, ty) = self.ex(ctx, part, env, None)?;
                    let Some(range) = ty.range() else {
                        return Err(self.refuse(
                            ctx,
                            part,
                            "an item of a tuple other than an integer",
                        ));
                    };
                    inside &= values.contains(&range);
                    printed.push(bare(&code));
                }
                Ok((format!("({})", printed.join(", ")), inside))
            }
        }
    }

    /// `x \in s` or `x \notin s` (`member`), `s` a value of the bitset struct `name`, through
    /// `contains`, which is false for an `x` outside the struct's elements.
    pub(super) fn subset_member(
        &mut self,
        ctx: DefId,
        (x, s): (&Expr, &str),
        member: bool,
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let (x, _) = self.set_item(ctx, x, env, name)?;
        let test = format!("{}.contains({x})", paren(s));
        let code = if member { test } else { format!("!{test}") };
        Ok((code, RustType::Bool))
    }

    /// `a \subseteq b`, `a \cup b`, `a \cap b` or `a \ b` (`op`), `a` the value `left`, of type
    /// `at`, of the bitset struct `name`. `a \cup {x, ...}` adds the elements with `with`. Only
    /// `\cup` takes a set that may lack an element, and its result may lack it too.
    pub(super) fn subset_op(
        &mut self,
        ctx: DefId,
        (expr, op): (&Expr, Builtin),
        (first, left, at): (&Expr, &str, &RustType),
        right: &Expr,
        env: &mut Env,
        name: &str,
    ) -> Result<Printed, GenError> {
        let set = RustType::subset(name);
        if let (Builtin::Cup, ExprKind::SetEnum(items)) = (op, &right.kind) {
            let left = (paren(left), at.may_lack());
            return self.with_items(ctx, (&left.0, left.1), items, env, name);
        }
        let (b, bt) = self.ex(ctx, right, env, Some(&set))?;
        if bt.declared() != set {
            return Err(self.refuse(ctx, expr, &format!("a set operation of {name} and {bt:?}")));
        }
        if op != Builtin::Cup {
            self.check_whole(ctx, first, at, "a set operation on")?;
            self.check_whole(ctx, right, &bt, "a set operation on")?;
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
            at.merge(&bt)?
        };
        Ok((code, ty))
    }
}
