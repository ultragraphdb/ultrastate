// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind, Scope};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, is_simple, uses};
use crate::utils::names::snake;
use crate::{GenError, RustType};

impl Printer<'_> {
    /// A call: a standard operator inline, a module-level operator as a function call (a
    /// constant operator with an integer value as its `pub const`) printed for the sequence
    /// or bitset struct `want` names, a `LET` definition by its local when one holds it, inlined
    /// otherwise.
    pub(crate) fn call(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let ExprKind::Call { def, scope, args } = &expr.kind else {
            return Err(GenError::Internal("a call expected".to_owned()));
        };
        if !self.is_user(*def) {
            let name = self.model.module().definition_name(*def).to_owned();
            if let Some(printed) = self.seq_op(ctx, expr, &name, args, env, want)? {
                return Ok(printed);
            }
            return self.std_op(ctx, expr, &name, args, env);
        }
        match scope {
            Scope::Global => {
                if args.is_empty()
                    && let Some(found) = self.sentinel(*def)
                {
                    return Ok(found);
                }
                let mut printed = Vec::new();
                for arg in args {
                    printed.push(self.ex(ctx, arg, env, None)?);
                }
                let tys: Vec<RustType> = printed.iter().map(|(_, t)| t.clone()).collect();
                let (name, ty) = self.instance_at(*def, &tys, want)?;
                let codes: Vec<String> = printed.iter().map(|(c, _)| bare(c)).collect();
                Ok((format!("{name}({})", codes.join(", ")), ty))
            }
            Scope::Up(_) => self.let_call(ctx, expr, env, want),
            Scope::Instance { .. } => Err(self.refuse(ctx, expr, "an operator of an INSTANCE")),
        }
    }

    /// A `LET` definition: by its local or its closure when one holds it, and otherwise inlined,
    /// an argument that is a name or a literal substituted and any other bound once with `let`.
    /// An inlined call of a definition that may become a closure is recorded.
    fn let_call(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let ExprKind::Call {
            def,
            scope: Scope::Up(hops),
            args,
        } = &expr.kind
        else {
            return Err(GenError::Internal(
                "a call of a LET definition expected".to_owned(),
            ));
        };
        let def = *def;
        let parent = env.ancestor(*hops)?;
        if args.is_empty()
            && let Some(bound) = env.bound_let(def, parent)
        {
            return Ok(bound);
        }
        if let Some(closure) = env.closure(def, parent) {
            return self.closure_call(ctx, expr, (&closure, args), env, want);
        }
        let mut printed = Vec::new();
        for arg in args {
            printed.push(self.ex(ctx, arg, env, None)?);
        }
        if let Some(calls) = self.seen.get_mut(&def) {
            let tys = printed.iter().map(|(_, t)| t.clone()).collect();
            calls.push((tys, want.cloned()));
        }
        self.inline_call(def, parent, printed, env, want)
    }

    /// The body of the `LET` definition `def`, whose definitions are those of the frame
    /// `parent`, inlined with the printed arguments `printed`.
    fn inline_call(
        &mut self,
        def: DefId,
        parent: usize,
        printed: Vec<Printed>,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let spec = self.spec();
        let names: Vec<String> = spec
            .param_names
            .get(&def)
            .map(|names| names.iter().map(|n| snake(n.as_str())).collect())
            .unwrap_or_default();
        let DefBody::Expr(body) = &spec.def(def).body else {
            return Err(GenError::unsupported(
                format!("the LET function definition {}", spec.def(def).name),
                Some(self.model.module().definition_location(def)),
            ));
        };
        let saved = env.push(Some(parent));
        let mut locals = Vec::new();
        for (slot, (n, (code, ty))) in names.iter().zip(printed).enumerate() {
            if is_simple(&code) {
                env.bind(slot, bare(&code), ty);
                continue;
            }
            let local = self.fresh(n);
            locals.push((local.clone(), code));
            env.bind(slot, local, ty);
        }
        let (code, ty) = self.ex(def, body, env, want)?;
        env.cur = saved;
        for (local, _) in &locals {
            self.release(local);
        }
        let lets: String = locals
            .iter()
            .filter(|(local, _)| uses(&code, local))
            .map(|(local, value)| format!("let {local} = {}; ", bare(value)))
            .collect();
        if lets.is_empty() {
            Ok((code, ty))
        } else {
            Ok((format!("{{ {lets}{} }}", bare(&code)), ty))
        }
    }
}
