// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::{HashMap, HashSet};

use tla_tools_resolve::{DefBody, DefId, Expr};

use super::printer_let::settled;
use super::{Calls, Printer};
use crate::types::env::Env;
use crate::types::let_closure::LetClosure;
use crate::utils::code::{bare, uses};
use crate::utils::let_uses::let_uses;
use crate::utils::names::snake;
use crate::{GenError, RustType};

impl Printer<'_> {
    /// The calls of each of `defs` but those of `unbound` that has parameters and that `expr`
    /// calls twice or more, met while `expr` is printed with each of them inlined; nothing
    /// printed stays. Empty when that printing fails.
    pub(super) fn closure_calls(
        &mut self,
        ctx: DefId,
        (expr, defs, unbound): (&Expr, &[(DefId, usize)], &HashSet<DefId>),
        env: &mut Env,
        want: Option<&RustType>,
    ) -> HashMap<DefId, Calls> {
        let spec = self.spec();
        let candidates: Vec<DefId> = defs
            .iter()
            .map(|(d, _)| *d)
            .filter(|d| !unbound.contains(d))
            .filter(|d| {
                let info = spec.def(*d);
                !info.params.is_empty() && matches!(info.body, DefBody::Expr(_))
            })
            .filter(|d| let_uses(spec, expr, *d, &env.held()).0 >= 2)
            .collect();
        if candidates.is_empty() {
            return HashMap::new();
        }
        let saved = self.snapshot(env);
        for def in &candidates {
            let _previous = self.seen.insert(*def, Vec::new());
        }
        let mut inlined = unbound.clone();
        inlined.extend(candidates.iter().copied());
        let probe = self.bind_and_print(ctx, (expr, defs, &inlined), &mut Vec::new(), env, want);
        let calls = candidates
            .iter()
            .filter_map(|def| Some((*def, self.seen.remove(def)?)))
            .collect();
        self.restore(&saved, env);
        if probe.is_ok() { calls } else { HashMap::new() }
    }

    /// The `LET` definition `def`, called with `calls`, as a closure defined before the `IN`
    /// body: its value and the closure, or `None` to inline it at each call.
    ///
    /// Each parameter takes the type its arguments join, and the body the type the first call
    /// expects; a call that expects another fails in [`Printer::closure_call`]. A parameter the
    /// body does not read is left out, so its arguments are not evaluated, as inlined. Defining
    /// a closure evaluates nothing and each call evaluates the body and the arguments it reads
    /// where the inlined body would, so a closure needs no call evaluated whenever the `IN`
    /// body is.
    pub(super) fn let_closure(
        &mut self,
        def: DefId,
        calls: &Calls,
        env: &mut Env,
    ) -> Option<(String, LetClosure)> {
        let info = self.spec().def(def);
        let DefBody::Expr(body) = &info.body else {
            return None;
        };
        let (first, want) = calls.first()?;
        let mut tys = first.clone();
        for (args, _) in calls {
            for (ty, arg) in tys.iter_mut().zip(args) {
                *ty = ty.merge(arg).ok()?;
            }
        }
        let saved = self.snapshot(env);
        let closure = self.print_closure(def, body, (&tys, want.as_ref()), env);
        if closure.is_none() {
            self.restore(&saved, env);
        }
        closure
    }

    /// The closure of the `LET` definition `def` whose body is `body`, its parameters of
    /// `tys` and its body printed for `want`.
    fn print_closure(
        &mut self,
        def: DefId,
        body: &Expr,
        (tys, want): (&[RustType], Option<&RustType>),
        env: &mut Env,
    ) -> Option<(String, LetClosure)> {
        let spec = self.spec();
        let frame = env.cur;
        let back = env.push(Some(frame));
        let sources = spec.param_names.get(&def).into_iter().flatten();
        let names: Vec<String> = sources.map(|p| self.fresh(&snake(p.as_str()))).collect();
        for (slot, (n, t)) in names.iter().zip(tys).enumerate() {
            env.bind(slot, n.clone(), t.clone());
        }
        let printed = self.ex(def, body, env, want);
        env.cur = back;
        for n in &names {
            self.release(n);
        }
        let (code, ty) = printed.ok()?;
        if !settled(&ty) {
            return None;
        }
        let mut params = Vec::new();
        let mut taken = Vec::new();
        for (n, t) in names.iter().zip(tys) {
            if uses(&code, n) {
                taken.push(format!("{n}: {}", t.compute_type().ok()?));
                params.push(Some(t.clone()));
            } else {
                params.push(None);
            }
        }
        let value = format!(
            "move |{}| -> {} {{ {} }}",
            taken.join(", "),
            ty.compute_type().ok()?,
            bare(&code)
        );
        let name = self.fresh(&snake(spec.def(def).name.as_str()));
        let want = want.cloned();
        Some((
            value,
            LetClosure {
                frame,
                name,
                ty,
                params,
                want,
            },
        ))
    }

    /// The call of the closure `closure` with `args`, written in the definition `ctx`, where
    /// the context expects `want`: the arguments of the parameters it takes.
    ///
    /// # Errors
    /// [`GenError::Unsupported`] when an argument's type falls outside its parameter's, or
    /// `want` differs from the type the closure was printed for: the definition is then printed
    /// inlined.
    pub(super) fn closure_call(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        (closure, args): (&LetClosure, &[Expr]),
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<(String, RustType), GenError> {
        let outside = "a call outside the types of its LET closure";
        if want != closure.want.as_ref() {
            return Err(self.refuse(ctx, expr, outside));
        }
        let mut codes = Vec::new();
        for (arg, param) in args.iter().zip(&closure.params) {
            let Some(param) = param else { continue };
            let (code, ty) = self.ex(ctx, arg, env, None)?;
            if param.merge(&ty).ok().as_ref() != Some(param) {
                return Err(self.refuse(ctx, expr, outside));
            }
            codes.push(bare(&code));
        }
        Ok((
            format!("{}({})", closure.name, codes.join(", ")),
            closure.ty.clone(),
        ))
    }
}
