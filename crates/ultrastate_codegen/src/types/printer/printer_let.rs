// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind, Scope};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, is_simple, is_untyped, uses};
use crate::utils::helpers::helpers;
use crate::utils::let_uses::{let_uses, visit_calls};
use crate::utils::names::{is_keyword, snake};
use crate::{GenError, RustType};

/// A `LET` definition bound before its `IN` body: the definition, the local and its value.
type Binding = (DefId, String, String);

impl Printer<'_> {
    /// The `LET`s whose `IN` body `expr`, written in the definition `ctx`, is, outermost first,
    /// leaving out those whose `IN` body the printer is already in.
    pub(crate) fn in_body(&self, ctx: DefId, expr: &Expr) -> Vec<usize> {
        let module = self.spec().def(ctx).module;
        self.lets
            .at(module, expr.span.start)
            .iter()
            .filter(|g| !self.entered.contains(g))
            .copied()
            .collect()
    }

    /// `expr`, the `IN` body of the `LET`s `groups`, as `{ let q = <body>; <expr> }` for each
    /// definition `q` bound once, in the order written, so that a later one reads an earlier one.
    pub(crate) fn let_in(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        groups: &[usize],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        self.entered.extend(groups);
        let mut lets: Vec<Binding> = Vec::new();
        // The arms of a function's top-level CASE become functions of their own, which take no
        // local of their caller; no use in an arm is evaluated whenever the CASE is anyway.
        if self.top.is_none() {
            let defs: Vec<DefId> = groups
                .iter()
                .flat_map(|g| self.lets.group(*g).to_vec())
                .collect();
            for def in defs {
                if let Some((name, value, ty)) = self.bind_let(expr, def, env) {
                    env.bind_let(def, name.clone(), ty);
                    lets.push((def, name, value));
                }
            }
        }
        let printed = self.ex(ctx, expr, env, want);
        for (def, name, _) in &lets {
            let _bound = env.lets.remove(def);
            self.release(name);
        }
        for g in groups {
            let _left = self.entered.remove(g);
        }
        let (code, ty) = printed?;
        Ok((with_lets(code, &lets), ty))
    }

    /// The local, value and type of the `LET` definition `def` computed once before `expr`, or
    /// `None` to print its body at each use.
    ///
    /// TLA+ evaluates a `LET` definition where it is used; a `let` before `expr` evaluates it
    /// whenever `expr` is evaluated. A helper's fallback then may run where no use would have
    /// evaluated the definition, and its `debug_assert!` fail: `witness` for a `CHOOSE` without a
    /// witness under `IF \E ... THEN`. So `def` is bound only when it has no parameters and
    /// `expr` uses it twice or more, one use evaluated whenever `expr` is (`let_uses`).
    fn bind_let(
        &mut self,
        expr: &Expr,
        def: DefId,
        env: &mut Env,
    ) -> Option<(String, String, RustType)> {
        let info = self.spec().def(def);
        let DefBody::Expr(body) = &info.body else {
            return None;
        };
        if !info.params.is_empty() {
            return None;
        }
        let (count, sure) = let_uses(self.spec(), expr, def);
        if count < 2 || !sure {
            return None;
        }
        let saved = (self.used.clone(), env.cur, env.variant.clone());
        let _back = env.push(Some(saved.1));
        let printed = self.ex(def, body, env, None);
        env.cur = saved.1;
        // A body that needs the type its use expects, as a string literal does, is printed at
        // each use.
        let Ok((value, ty)) = printed else {
            (self.used, _, env.variant) = saved;
            return None;
        };
        if is_simple(&value) || is_untyped(&value) || !settled(&ty) {
            return None;
        }
        let stem = self.let_stem(expr, &snake(info.name.as_str()));
        Some((self.fresh(&stem), value, ty))
    }

    /// `stem`, or `stem_value` when `stem` is a Rust keyword, a helper's name or the name of a
    /// function `expr` calls, which a local of that name would hide.
    fn let_stem(&self, expr: &Expr, stem: &str) -> String {
        let spec = self.spec();
        let mut called = HashSet::new();
        visit_calls(spec, expr, &mut |call, _| {
            if let ExprKind::Call {
                def,
                scope: Scope::Global,
                ..
            } = &call.kind
            {
                let _new = called.insert(snake(spec.def(*def).name.as_str()));
            }
        });
        let helper = helpers(0).iter().any(|(name, _)| *name == stem);
        if is_keyword(stem) || helper || called.contains(stem) {
            format!("{stem}_value")
        } else {
            stem.to_owned()
        }
    }
}

/// Whether `ty` is the same wherever the value is used: fixed, and no set literal whose domain
/// the context sets.
fn settled(ty: &RustType) -> bool {
    match ty {
        RustType::Bits(domain) => !domain.is_empty(),
        RustType::Array(_, _, element) | RustType::Opt(element) | RustType::Seq(_, _, element) => {
            settled(element)
        }
        RustType::Unknown => false,
        RustType::Int(_)
        | RustType::Bool
        | RustType::Enum(_)
        | RustType::Struct(_)
        | RustType::Union(_) => true,
    }
}

/// `code` after the `let` of each of `lets` that it or a later `let` reads.
fn with_lets(code: String, lets: &[Binding]) -> String {
    let mut readers = code.clone();
    let mut kept = Vec::new();
    for (_, name, value) in lets.iter().rev() {
        if uses(&readers, name) {
            kept.push(format!("let {name} = {}; ", bare(value)));
            readers.push(' ');
            readers.push_str(value);
        }
    }
    if kept.is_empty() {
        return code;
    }
    kept.reverse();
    format!("{{ {}{} }}", kept.concat(), bare(&code))
}
