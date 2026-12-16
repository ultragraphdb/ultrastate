// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls an expression makes as the printer prints it, and whether the printed Rust
//! evaluates each whenever it evaluates the expression.
//!
//! A part is evaluated whenever its whole is when the printed whole computes it before any
//! branch: an operand of `=`, `#`, `~`, arithmetic, a comparison or a set operation, an argument
//! of a module-level operator, an element of a set or sequence literal, a field of a record, a
//! function and its argument, a record of `.f`, the base of an `EXCEPT` and its first key, the
//! condition of an `IF`, the left operand of `/\`, `\/` and `=>`, and the set of the first bound
//! of a quantifier, a `CHOOSE`, a set filter or a set map. Every other part may go unevaluated: a
//! branch of an `IF` or `CASE`, a right operand of `/\`, `\/` and `=>`, the body of a quantifier,
//! `CHOOSE`, set filter, set map or function, which a closure computes, the value of an `EXCEPT`
//! update at a key, and the arguments of a `LET` definition, which its body may not use.

use tla_tools_resolve::{
    Builtin, DefBody, DefId, ExceptKey, ExceptUpdate, Expr, ExprKind, Scope, Spec,
};

/// Visits each call `expr` makes with whether it is evaluated whenever `expr` is. A call of a
/// `LET` definition also visits the definition's body, which the printer prints at the call.
pub(crate) fn visit_calls(spec: &Spec, expr: &Expr, f: &mut impl FnMut(&Expr, bool)) {
    walk(spec, expr, true, &mut Vec::new(), f);
}

/// How many calls of `def` the printed `expr` makes, and whether one of them is evaluated
/// whenever `expr` is. A call of a definition of `bound`, which a local or a closure holds,
/// prints no body.
pub(crate) fn let_uses(spec: &Spec, expr: &Expr, def: DefId, bound: &[DefId]) -> (usize, bool) {
    let mut count = (0, false);
    walk(spec, expr, true, &mut bound.to_vec(), &mut |call, sure| {
        if matches!(&call.kind, ExprKind::Call { def: d, .. } if *d == def) {
            count.0 += 1;
            count.1 |= sure;
        }
    });
    count
}

/// Whether `cond` evaluates `def` whenever its value is `value`: a true conjunction evaluates
/// each conjunct, a false disjunction each disjunct, and a false implication both sides.
pub(crate) fn evaluated_when(
    spec: &Spec,
    cond: &Expr,
    value: bool,
    def: DefId,
    bound: &[DefId],
) -> bool {
    let given = |part: &Expr, holds: bool| evaluated_when(spec, part, holds, def, bound);
    if let ExprKind::And(items) = &cond.kind
        && value
    {
        return items.iter().any(|item| given(item, true));
    }
    if let ExprKind::Or(items) = &cond.kind
        && !value
    {
        return items.iter().any(|item| given(item, false));
    }
    if let ExprKind::Builtin { op, args } = &cond.kind {
        if *op == Builtin::Not {
            return args.iter().any(|arg| given(arg, !value));
        }
        if *op == Builtin::Implies && !value {
            return args
                .iter()
                .zip([true, false])
                .any(|(arg, holds)| given(arg, holds));
        }
    }
    let_uses(spec, cond, def, bound).1
}

/// Visits `expr`, evaluated whenever the root is when `sure`; `path` holds the `LET`
/// definitions whose bodies the walk doesn't enter: those it is in, and those bound.
fn walk(
    spec: &Spec,
    expr: &Expr,
    sure: bool,
    path: &mut Vec<DefId>,
    f: &mut impl FnMut(&Expr, bool),
) {
    if matches!(expr.kind, ExprKind::Call { .. }) {
        call(spec, expr, sure, path, f);
        return;
    }
    for (part, evaluated) in parts(expr) {
        walk(spec, part, sure && evaluated, path, f);
    }
}

/// The parts of `expr`, a call's aside, each with whether it is evaluated whenever `expr` is.
fn parts(expr: &Expr) -> Vec<(&Expr, bool)> {
    match &expr.kind {
        ExprKind::Builtin {
            op: Builtin::Implies,
            args,
        }
        | ExprKind::And(args)
        | ExprKind::Or(args) => first_evaluated(args),
        ExprKind::Builtin { args, .. } | ExprKind::SetEnum(args) | ExprKind::Tuple(args) => {
            args.iter().map(|e| (e, true)).collect()
        }
        ExprKind::Record(fields) => fields.iter().map(|(_, e)| (e, true)).collect(),
        ExprKind::If {
            cond,
            then,
            otherwise,
        } => vec![(&**cond, true), (&**then, false), (&**otherwise, false)],
        ExprKind::Case { arms, other } => arms
            .iter()
            .flat_map(|(c, b)| [(c, false), (b, false)])
            .chain(other.iter().map(|o| (&**o, false)))
            .collect(),
        ExprKind::Quant { bounds, body, .. } | ExprKind::SetMap { bounds, body } => bounds
            .iter()
            .zip(0..)
            .map(|(b, i)| (&b.set, i == 0))
            .chain([(&**body, false)])
            .collect(),
        ExprKind::Function { bounds, body } => bounds
            .iter()
            .map(|b| (&b.set, false))
            .chain([(&**body, false)])
            .collect(),
        ExprKind::Choose { set, body, .. } => set
            .iter()
            .map(|s| (&**s, true))
            .chain([(&**body, false)])
            .collect(),
        ExprKind::SetFilter { bound, pred } => vec![(&bound.set, true), (&**pred, false)],
        ExprKind::FuncApp { func, args } => [(&**func, true)]
            .into_iter()
            .chain(args.iter().map(|e| (e, true)))
            .collect(),
        ExprKind::Dot { record, .. } => vec![(&**record, true)],
        ExprKind::Except { base, updates } => except_parts(base, updates),
        // `call` visits a call's arguments. Literals and locals have no parts; the printer
        // refuses the rest.
        ExprKind::Call { .. }
        | ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Var(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_)
        | ExprKind::CallParam { .. }
        | ExprKind::CallConst { .. }
        | ExprKind::OpArg(_)
        | ExprKind::UnboundedQuant { .. }
        | ExprKind::RecordSet(_)
        | ExprKind::FuncSet { .. }
        | ExprKind::Product(_)
        | ExprKind::BoxAction { .. }
        | ExprKind::AngleAction { .. }
        | ExprKind::Fairness { .. } => Vec::new(),
    }
}

/// `items`, the first evaluated whenever their whole is, the others not: operands of `/\`, `\/`
/// and `=>`.
fn first_evaluated(items: &[Expr]) -> Vec<(&Expr, bool)> {
    items.iter().zip(0..).map(|(e, i)| (e, i == 0)).collect()
}

/// The parts of `[base EXCEPT updates]`: the base, each update's first key, which an `if let`
/// tests, and its later keys and value, which run inside it; a value at a field path alone runs
/// unconditionally.
fn except_parts<'e>(base: &'e Expr, updates: &'e [ExceptUpdate]) -> Vec<(&'e Expr, bool)> {
    let mut out = vec![(base, true)];
    for update in updates {
        let mut keyed = false;
        for key in &update.path {
            if let ExceptKey::Apply(keys) = key {
                out.extend(keys.iter().map(|k| (k, !keyed)));
                keyed = true;
            }
        }
        out.push((&update.value, !keyed));
    }
    out
}

/// Visits the call `expr`: its arguments, and the body of a `LET` definition it calls unless
/// `path` holds it.
fn call(
    spec: &Spec,
    expr: &Expr,
    sure: bool,
    path: &mut Vec<DefId>,
    f: &mut impl FnMut(&Expr, bool),
) {
    let ExprKind::Call { def, scope, args } = &expr.kind else {
        return;
    };
    f(expr, sure);
    match scope {
        Scope::Global => args.iter().for_each(|arg| walk(spec, arg, sure, path, f)),
        Scope::Up(_) => {
            args.iter().for_each(|arg| walk(spec, arg, false, path, f));
            if let DefBody::Expr(body) = &spec.def(*def).body
                && !path.contains(def)
            {
                path.push(*def);
                walk(spec, body, sure, path, f);
                let _left = path.pop();
            }
        }
        Scope::Instance { .. } => {}
    }
}

#[cfg(test)]
#[path = "../../tests/utils/let_uses_tests.rs"]
mod let_uses_tests;
