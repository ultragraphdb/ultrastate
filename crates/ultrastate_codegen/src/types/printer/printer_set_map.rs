// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::bound_iter::BoundIter;
use crate::types::env::Env;
use crate::utils::code::{bare, uses};
use crate::{GenError, RustType};

impl Printer<'_> {
    /// `{e : x \in S}` as a fold over `S` that inserts `e` for each `x`: into the bitset struct
    /// the context expects, through `with`, or else into a bitset of integers, through `bit`,
    /// whose elements take the values `e` may.
    pub(crate) fn set_map(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let ExprKind::SetMap { body, bounds } = &expr.kind else {
            return Err(GenError::Internal("a set map expected".to_owned()));
        };
        let [bound] = bounds.as_slice() else {
            return Err(self.refuse(ctx, expr, "a set map of more than one bound"));
        };
        let slot = self.one_slot(ctx, expr, &bound.pattern)?;
        let BoundIter {
            code: it, range, ..
        } = self.iter_of(ctx, &bound.set, env)?;
        let name = self.bound_name(ctx, env, &bound.set)?;
        let acc = self.fresh("acc");
        env.bind(slot, name.clone(), RustType::Int(range));
        let printed = self.inserted(ctx, (expr, body), &acc, env, want);
        self.release(&acc);
        self.release(&name);
        let (item, empty, insert, ty) = printed?;
        let x = if uses(&item, &name) {
            name.as_str()
        } else {
            "_"
        };
        Ok((format!("{it}.fold({empty}, |{acc}, {x}| {insert})"), ty))
    }

    /// The element `body` of a set map printed, the empty set, the insertion of the element
    /// into the set the local `acc` holds, and the set's type.
    fn inserted(
        &mut self,
        ctx: DefId,
        (expr, body): (&Expr, &Expr),
        acc: &str,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<(String, String, String, RustType), GenError> {
        if let Some(RustType::Subset(set, _)) = want {
            let (item, inside) = self.set_item(ctx, body, env, set)?;
            self.table.note_with(set, inside);
            let insert = format!("{acc}.with({item})");
            return Ok((
                item,
                format!("{set}::EMPTY"),
                insert,
                RustType::Subset(set.clone(), !inside),
            ));
        }
        let (code, ty) = self.ex(ctx, body, env, None)?;
        let Some(range) = ty.range() else {
            return Err(self.refuse(
                ctx,
                expr,
                "a set map of other than integers, where no set of them is expected",
            ));
        };
        let domain = self.table.note_set(range, &self.at(ctx, body))?;
        let insert = format!("{acc} | bit({})", bare(&code));
        Ok((code, "0".to_owned(), insert, RustType::Bits(domain)))
    }
}
