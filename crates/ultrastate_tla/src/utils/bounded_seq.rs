// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! `BSeq`, the sequences of a capacity, of the library module `BoundedSeq`
//! (`crates/ultrastate_tla/tla/BoundedSeq.tla`).

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind, Local, Pattern, Scope};

use crate::TlaModule;

/// The name the typer recognizes.
pub(crate) const NAME: &str = "BSeq";

/// Whether the call `expr` applies `BSeq` to two arguments.
pub(crate) fn is_call(module: &TlaModule, expr: &Expr) -> bool {
    matches!(&expr.kind, ExprKind::Call { def, args, .. }
        if args.len() == 2 && !module.is_standard(*def) && module.definition_name(*def) == NAME)
}

/// Whether `def` is `BoundedSeq`'s definition, up to its parameters' names and its layout:
/// `BSeq(S, n) == UNION {[1..k -> S] : k \in 0..n}`.
pub(crate) fn is_canonical(module: &TlaModule, def: DefId) -> bool {
    let info = module.spec().def(def);
    let DefBody::Expr(body) = &info.body else {
        return false;
    };
    let ExprKind::Builtin {
        op: Builtin::Union,
        args,
    } = &body.kind
    else {
        return false;
    };
    let [map] = args.as_slice() else {
        return false;
    };
    let ExprKind::SetMap {
        body: functions,
        bounds,
    } = &map.kind
    else {
        return false;
    };
    let ([bound], ExprKind::FuncSet { domain, range }) = (bounds.as_slice(), &functions.kind)
    else {
        return false;
    };
    let Pattern::Names(slots) = &bound.pattern else {
        return false;
    };
    let [k] = slots.as_slice() else {
        return false;
    };
    info.params == [0, 0]
        && info.depth == 0
        && *k > 1
        && is_local(range, 0)
        && is_range(module, domain, 1, *k)
        && is_range(module, &bound.set, 0, 1)
}

/// Whether `expr` is the local `slot` of the definition's own frame.
fn is_local(expr: &Expr, slot: usize) -> bool {
    matches!(expr.kind, ExprKind::Local(Local { hops: 0, slot: s }) if s == slot)
}

/// Whether `expr` is the standard range `low..x`, `x` the local `slot`.
fn is_range(module: &TlaModule, expr: &Expr, low: i64, slot: usize) -> bool {
    let ExprKind::Call {
        def,
        scope: Scope::Global,
        args,
    } = &expr.kind
    else {
        return false;
    };
    let [first, second] = args.as_slice() else {
        return false;
    };
    module.is_standard(*def)
        && module.definition_name(*def) == ".."
        && matches!(first.kind, ExprKind::Int(value) if value == low)
        && is_local(second, slot)
}

/// Whether `expr` is a constant: an integer, a declared constant, a module-level definition
/// without parameters whose body is a constant, or a standard operator applied to constants.
pub(crate) fn is_constant(module: &TlaModule, expr: &Expr) -> bool {
    is_constant_within(module, expr, &mut Vec::new())
}

/// [`is_constant`], with the definitions on the path to `expr`, each entered once.
fn is_constant_within(module: &TlaModule, expr: &Expr, path: &mut Vec<DefId>) -> bool {
    if matches!(expr.kind, ExprKind::Int(_) | ExprKind::Const(_)) {
        return true;
    }
    let ExprKind::Call {
        def,
        scope: Scope::Global,
        args,
    } = &expr.kind
    else {
        return false;
    };
    if module.is_standard(*def) {
        return args.iter().all(|arg| is_constant_within(module, arg, path));
    }
    let info = module.spec().def(*def);
    let DefBody::Expr(body) = &info.body else {
        return false;
    };
    if !args.is_empty() || info.depth > 0 || path.contains(def) {
        return false;
    }
    path.push(*def);
    let constant = is_constant_within(module, body, path);
    let _entered = path.pop();
    constant
}
