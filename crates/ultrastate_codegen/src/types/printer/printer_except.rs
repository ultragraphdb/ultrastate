// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefId, ExceptKey, ExceptUpdate, Expr, ExprKind};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, uses};
use crate::utils::names::snake;
use crate::{GenError, RustType};

impl Printer<'_> {
    /// `[b EXCEPT !.f = v, ![k] = w]` as a mutable copy of `b` with each update applied. A key
    /// outside a function's domain leaves the function as it is, as in TLA+; a sequence's item is
    /// updated through `item_mut`, whose fallback leaves the sequence as it is.
    pub(crate) fn except(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Except { base, updates } = &expr.kind else {
            return Err(GenError::Internal("an EXCEPT expected".to_owned()));
        };
        let (b, mut ty) = self.ex(ctx, base, env, None)?;
        let r = self.fresh("r");
        let mut code = format!("{{ let mut {r} = {}; ", bare(&b));
        let mut olds = Vec::new();
        for update in updates {
            let (line, updated) = self.update(ctx, (&r, &ty), update, &mut olds, env)?;
            code.push_str(&line);
            ty = updated;
        }
        code.push_str(&format!("{r} }}"));
        for name in olds.iter().chain([&r]) {
            self.release(name);
        }
        Ok((code, ty))
    }

    /// The statement that applies `update` to the copy `r` of type `bt`, and the copy's type
    /// after it. The local of `@` is added to `olds` when the rest of the block sees it: when
    /// the value reads it outside an `if let`.
    fn update(
        &mut self,
        ctx: DefId,
        (r, bt): (&str, &RustType),
        update: &ExceptUpdate,
        olds: &mut Vec<String>,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ty = self.path_ty(bt, &update.path)?;
        let old = self.fresh("old");
        let mut lvalue = r.to_owned();
        let mut deref = false;
        let mut guards = Vec::new();
        let mut slots = Vec::new();
        for (depth, key) in update.path.iter().enumerate() {
            match key {
                ExceptKey::Field(f) => {
                    lvalue = format!("{lvalue}.{}", snake(f.as_str()));
                    deref = false;
                }
                ExceptKey::Apply(keys) => {
                    let [key_expr] = keys.as_slice() else {
                        return Err(GenError::unsupported(
                            "an EXCEPT key of more than one value",
                            None,
                        ));
                    };
                    let (k, _) = self.ex(ctx, key_expr, env, None)?;
                    let slot = self.fresh("slot");
                    let container =
                        self.path_ty(bt, update.path.get(..depth).unwrap_or_default())?;
                    let place = if deref {
                        format!("*{lvalue}")
                    } else {
                        lvalue.clone()
                    };
                    let entry = self.entry(&container, (&lvalue, &place), &bare(&k));
                    guards.push(format!("if let Some({slot}) = {entry} {{ "));
                    lvalue = slot.clone();
                    slots.push(slot);
                    deref = true;
                }
            }
        }
        let target = if deref { format!("*{lvalue}") } else { lvalue };
        env.bind(update.at, old.clone(), ty.clone());
        let (v, vt) = self.ex(ctx, &update.value, env, Some(&ty))?;
        let read = if uses(&v, &old) {
            format!("let {old} = {}; ", ty.load(&target))
        } else {
            String::new()
        };
        let closing = "} ".repeat(guards.len());
        if read.is_empty() || !guards.is_empty() {
            self.release(&old);
        } else {
            olds.push(old);
        }
        for slot in &slots {
            self.release(slot);
        }
        let line = format!(
            "{}{read}{target} = {}; {closing}",
            guards.join(""),
            ty.store(&v)
        );
        Ok((line, self.with_part(bt, &update.path, &vt)?))
    }

    /// The entry at the key `k` of `lvalue`, of type `container`, to update, as an `Option`: a
    /// sequence's item through `item_mut`, an array's entry through `at_mut`. `place` is
    /// `lvalue` dereferenced when `lvalue` is a slot an outer key took.
    fn entry(&mut self, container: &RustType, (lvalue, place): (&str, &str), k: &str) -> String {
        if let RustType::Seq(name, _, _) = container {
            self.table.use_seq(name, "item_mut");
            return format!("{lvalue}.item_mut({k})");
        }
        format!("at_mut(&mut {place}, {k})")
    }
}
