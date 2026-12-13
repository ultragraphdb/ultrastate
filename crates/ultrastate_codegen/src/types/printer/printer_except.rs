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
    /// outside a function's domain leaves the function as it is, as in TLA+.
    pub(crate) fn except(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
    ) -> Result<Printed, GenError> {
        let ExprKind::Except { base, updates } = &expr.kind else {
            return Err(GenError::Internal("an EXCEPT expected".to_owned()));
        };
        let (b, bt) = self.ex(ctx, base, env, None)?;
        let r = self.fresh("r");
        let mut code = format!("{{ let mut {r} = {}; ", bare(&b));
        for update in updates {
            let line = self.update(ctx, &r, &bt, update, env)?;
            code.push_str(&line);
        }
        code.push_str(&format!("{r} }}"));
        self.release(&r);
        Ok((code, bt))
    }

    /// The statement that applies `update` to the copy `r` of type `bt`.
    fn update(
        &mut self,
        ctx: DefId,
        r: &str,
        bt: &RustType,
        update: &ExceptUpdate,
        env: &mut Env,
    ) -> Result<String, GenError> {
        let ty = self.path_ty(bt, &update.path)?;
        let old = self.fresh("old");
        let mut lvalue = r.to_owned();
        let mut deref = false;
        let mut guards = Vec::new();
        let mut slots = Vec::new();
        for key in &update.path {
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
                    guards.push(format!(
                        "if let Some({slot}) = usize::try_from({}).ok().and_then(|i| {lvalue}.get_mut(i)) {{ ",
                        bare(&k)
                    ));
                    lvalue = slot.clone();
                    slots.push(slot);
                    deref = true;
                }
            }
        }
        let target = if deref { format!("*{lvalue}") } else { lvalue };
        env.bind(update.at, old.clone(), ty.clone());
        let (v, _) = self.ex(ctx, &update.value, env, Some(&ty))?;
        let read = if uses(&v, &old) {
            format!("let {old} = {}; ", ty.load(&target))
        } else {
            String::new()
        };
        let closing = "} ".repeat(guards.len());
        self.release(&old);
        for slot in &slots {
            self.release(slot);
        }
        Ok(format!(
            "{}{read}{target} = {}; {closing}",
            guards.join(""),
            ty.store(&v)
        ))
    }
}
