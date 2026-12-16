// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{DefBody, DefId, Expr};

use super::{Printed, Printer};
use crate::types::env::Env;
use crate::utils::code::{bare, is_simple, is_untyped, use_count, uses};
use crate::utils::let_uses::{evaluated_when, let_uses};
use crate::utils::names::snake;
use crate::utils::total::is_total;
use crate::{GenError, RustType};

/// A `LET` definition bound before its `IN` body: the definition, the local, its value, and
/// whether the value is a closure.
pub(super) type Binding = (DefId, String, String, bool);

/// The condition of the `IF` an expression is a branch of, and its value there.
pub(super) type Taken<'e> = Option<(&'e Expr, bool)>;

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

    /// `expr`, a branch of an `IF` or a `CASE`: [`Printer::let_in`] for the `LET`s whose `IN`
    /// body it is and those around it.
    pub(super) fn branch(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        taken: Taken<'_>,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let groups = self.in_body(ctx, expr);
        self.let_in(ctx, expr, (&groups, taken), env, want)
    }

    /// `expr`, the `IN` body of the `LET`s `groups` or a branch in one, taken when `taken`
    /// holds, as `{ let q = <body>; <expr> }` for each definition `q` bound once, in the order
    /// written, so that a later one reads an earlier one: one without parameters, of `groups` or
    /// of a `LET` around `expr`, as [`Printer::due`] decides, one of `groups` with parameters as
    /// a closure as [`Printer::let_closure`] decides. A definition whose local the printed body reads once,
    /// in the value of another definition bound to a local, is printed there instead, and a
    /// closure called once is inlined: `expr` is printed again with them unbound.
    pub(crate) fn let_in(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        (groups, taken): (&[usize], Taken<'_>),
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        self.entered.extend(groups);
        let around = self.open.len();
        let own: Vec<(DefId, usize)> = groups
            .iter()
            .flat_map(|g| self.lets.group(*g).iter().map(|def| (*def, env.cur)))
            .collect();
        let spec = self.spec();
        let plain = |(def, _): &(DefId, usize)| spec.def(*def).params.is_empty();
        self.open.extend(own.iter().copied().filter(plain));
        // The arms of a function's top-level CASE become functions of their own, which take no
        // local of their caller; each arm binds the definitions it uses.
        let defs: Vec<(DefId, usize)> = if self.top.is_some() {
            Vec::new()
        } else {
            let outer = self.open.iter().take(around).copied();
            outer
                .chain(own)
                .filter(|def| !plain(def) || self.due(expr, def.0, taken, env))
                .collect()
        };
        let printed = if defs.is_empty() {
            self.ex(ctx, expr, env, want)
        } else {
            self.let_in_bound(ctx, expr, &defs, env, want)
        };
        self.open.truncate(around);
        for g in groups {
            let _left = self.entered.remove(g);
        }
        printed
    }

    /// Whether the `LET` definition `def`, which has no parameters, is computed once before
    /// `expr`, the `IN` body of its `LET` or a branch in it taken when `taken` holds.
    ///
    /// TLA+ evaluates a `LET` definition where it is used; a `let` before `expr` evaluates it
    /// whenever `expr` is evaluated. A helper's fallback then may run where no use would have
    /// evaluated the definition, and its `debug_assert!` fail: `witness` for a `CHOOSE` without a
    /// witness under `IF \E ... THEN`. So `def` is due only when no local holds it, `expr` uses
    /// it twice or more, and either no helper in it has a fallback (`is_total`) or one use is
    /// evaluated whenever `expr` is, in `expr` (`let_uses`) or in the condition that led to it
    /// (`evaluated_when`).
    fn due(&self, expr: &Expr, def: DefId, taken: Taken<'_>, env: &Env) -> bool {
        let held = env.held();
        if held.contains(&def) {
            return false;
        }
        let spec = self.spec();
        let (count, sure) = let_uses(spec, expr, def, &held);
        let evaluated =
            |(cond, value): (&Expr, bool)| evaluated_when(spec, cond, value, def, &held);
        let total = || match &spec.def(def).body {
            DefBody::Expr(body) => is_total(self.model.module(), body),
            DefBody::Function { .. } => false,
        };
        count >= 2 && (sure || taken.is_some_and(evaluated) || total())
    }

    /// [`Printer::let_in`] for the definitions `defs`, each with its frame.
    fn let_in_bound(
        &mut self,
        ctx: DefId,
        expr: &Expr,
        defs: &[(DefId, usize)],
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<Printed, GenError> {
        let saved = self.snapshot(env);
        let mut unbound = HashSet::new();
        loop {
            let start = self.bound.len();
            let mut closures = Vec::new();
            let scope = (expr, defs, &unbound);
            match self.bind_and_print(ctx, scope, &mut closures, env, want) {
                Ok((code, ty, lets)) => {
                    let lets = kept(&code, lets);
                    let once = self.unneeded(&code, &lets, start);
                    if once.is_empty() {
                        let values = lets.iter().filter(|l| !l.3).map(|l| l.2.clone());
                        self.bound.extend(values);
                        return Ok((with_lets(code, &lets), ty));
                    }
                    unbound.extend(once);
                }
                // A closure's types join those of its calls; inlined, each call has its own.
                Err(_) if !closures.is_empty() => unbound.extend(closures),
                // Inlined, a definition takes the type each use expects.
                Err(error) => {
                    let before = unbound.len();
                    unbound.extend(defs.iter().map(|(def, _)| *def));
                    if unbound.len() == before {
                        return Err(error);
                    }
                }
            }
            self.restore(&saved, env);
        }
    }

    /// `expr` printed with each of `defs` but those of `unbound` bound before it where
    /// [`Printer::bind_let`] or [`Printer::let_closure`] decides so, and the bindings; the
    /// definitions that became closures are added to `closures`.
    pub(super) fn bind_and_print(
        &mut self,
        ctx: DefId,
        (expr, defs, unbound): (&Expr, &[(DefId, usize)], &HashSet<DefId>),
        closures: &mut Vec<DefId>,
        env: &mut Env,
        want: Option<&RustType>,
    ) -> Result<(String, RustType, Vec<Binding>), GenError> {
        let calls = self.closure_calls(ctx, (expr, defs, unbound), env, want);
        let mut lets: Vec<Binding> = Vec::new();
        for (def, frame) in defs.iter().filter(|(d, _)| !unbound.contains(d)) {
            if let Some(calls) = calls.get(def) {
                if let Some((value, closure)) = self.let_closure(*def, calls, env) {
                    lets.push((*def, closure.name.clone(), value, true));
                    env.bind_closure(*def, closure);
                    closures.push(*def);
                }
            } else if let Some((name, value, ty)) = self.bind_let(*def, *frame, env) {
                env.bind_let((*def, *frame), name.clone(), ty);
                lets.push((*def, name, value, false));
            }
        }
        let printed = self.ex(ctx, expr, env, want);
        for (def, name, _, _) in &lets {
            let _bound = env.lets.remove(def);
            let _closure = env.closures.remove(def);
            self.release(name);
        }
        let (code, ty) = printed?;
        Ok((code, ty, lets))
    }

    /// The definitions of `lets` that need no binding: one bound to a local that `code` and the
    /// values of `lets` read once, in the value of another of `lets` bound to a local or of a
    /// definition bound since the `bound` value `start`; and a closure they call once, as a
    /// call the printer folds away leaves it. The value of a closure is no reader: it is
    /// computed at each call.
    fn unneeded(&self, code: &str, lets: &[Binding], start: usize) -> Vec<DefId> {
        let since = || self.bound.iter().skip(start).map(String::as_str);
        let reads = |name: &str| {
            let values = lets.iter().map(|(_, _, value, _)| use_count(value, name));
            use_count(code, name) + values.sum::<usize>()
        };
        let in_value = |name: &str| {
            let values = lets
                .iter()
                .filter(|(_, other, _, closure)| !closure && other != name)
                .map(|(_, _, value, _)| value.as_str());
            values.chain(since()).any(|v| uses(v, name))
        };
        lets.iter()
            .filter(|(_, name, _, closure)| {
                if *closure {
                    reads(name) < 2
                } else {
                    reads(name) == 1 && in_value(name)
                }
            })
            .map(|(def, _, _, _)| *def)
            .collect()
    }

    /// The local, value and type of the `LET` definition `def` of frame `frame`, or `None` to
    /// print its body at each use.
    fn bind_let(
        &mut self,
        def: DefId,
        frame: usize,
        env: &mut Env,
    ) -> Option<(String, String, RustType)> {
        let info = self.spec().def(def);
        let DefBody::Expr(body) = &info.body else {
            return None;
        };
        if !info.params.is_empty() {
            return None;
        }
        let saved = (
            self.checkpoint(),
            self.used.clone(),
            env.cur,
            env.variant.clone(),
            env.fields.clone(),
        );
        let _back = env.push(Some(frame));
        let printed = self.ex(def, body, env, None);
        env.cur = saved.2;
        // A body that needs the type its use expects, as a string literal does, is printed at
        // each use, and what printing it here added is dropped.
        match printed {
            Ok((value, ty)) if !is_simple(&value) && !is_untyped(&value) && settled(&ty) => {
                Some((self.fresh(&snake(info.name.as_str())), value, ty))
            }
            _ => {
                let checkpoint;
                (checkpoint, self.used, _, env.variant, env.fields) = saved;
                self.rollback(checkpoint);
                None
            }
        }
    }
}

/// Whether `ty` is the same wherever the value is used: fixed, and not the empty set, which is
/// of any type.
pub(super) fn settled(ty: &RustType) -> bool {
    match ty {
        RustType::Bits(domain) => !domain.is_empty(),
        RustType::Array(_, element) | RustType::Opt(element) | RustType::Seq(_, _, element) => {
            settled(element)
        }
        RustType::Unknown => false,
        RustType::Int(_)
        | RustType::Bool
        | RustType::Enum(_)
        | RustType::Subset(..)
        | RustType::Struct(..)
        | RustType::Union(..) => true,
    }
}

/// The bindings of `lets` that `code` or a later kept binding reads.
fn kept(code: &str, lets: Vec<Binding>) -> Vec<Binding> {
    let mut readers = code.to_owned();
    let mut kept = Vec::new();
    for binding in lets.into_iter().rev() {
        if uses(&readers, &binding.1) {
            readers.push(' ');
            readers.push_str(&binding.2);
            kept.push(binding);
        }
    }
    kept.reverse();
    kept
}

/// `code` after the `let` of each of `lets`.
fn with_lets(code: String, lets: &[Binding]) -> String {
    if lets.is_empty() {
        return code;
    }
    let bound: String = lets
        .iter()
        .map(|(_, name, value, _)| format!("let {name} = {}; ", bare(value)))
        .collect();
    format!("{{ {bound}{} }}", bare(&code))
}
