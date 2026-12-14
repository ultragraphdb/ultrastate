// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The first read of a slot of its definition's frame that an expression does not bind itself.

use tla_tools_resolve::{ExceptKey, ExceptUpdate, Expr, ExprKind, OpRef, Pattern};

use crate::utils::tree::children;

/// What the first read of a slot `expr` does not bind reads, by the expression that reads it.
pub(crate) enum UnboundRead<'e> {
    /// A parameter of the definition: one of its first `arity` slots.
    Parameter(&'e Expr),
    /// A variable bound around `expr` in the definition's body.
    Variable(&'e Expr),
}

/// The first read in `expr` of a slot of the frame of its definition, which takes `arity`
/// parameters, that `expr` does not bind: a parameter, or a variable a quantifier, filter,
/// function, `CHOOSE` or `@` around `expr` binds. `tla-rs` binds a definition's bound variables
/// in its own frame, after its parameters; frames further up are not read here.
pub(crate) fn unbound_read(expr: &Expr, arity: usize) -> Option<UnboundRead<'_>> {
    first(expr, arity, &mut Vec::new())
}

fn first<'e>(expr: &'e Expr, arity: usize, bound: &mut Vec<usize>) -> Option<UnboundRead<'e>> {
    if let Some(read) = local_read(expr, arity, bound) {
        return Some(read);
    }
    match &expr.kind {
        ExprKind::Quant { bounds, body, .. }
        | ExprKind::SetMap { bounds, body }
        | ExprKind::Function { bounds, body } => {
            let sets = bounds.iter().map(|b| &b.set);
            let slots = bounds.iter().flat_map(|b| slots_of(&b.pattern)).copied();
            scoped(sets, slots, body, arity, bound)
        }
        ExprKind::SetFilter { bound: b, pred } => {
            let slots = slots_of(&b.pattern).iter().copied();
            scoped([&b.set], slots, pred, arity, bound)
        }
        ExprKind::Choose { pattern, set, body } => {
            let slots = slots_of(pattern).iter().copied();
            scoped(set.as_deref(), slots, body, arity, bound)
        }
        ExprKind::UnboundedQuant { slots, body, .. } => {
            scoped([], slots.iter().copied(), body, arity, bound)
        }
        ExprKind::Except { base, updates } => except(base, updates, arity, bound),
        ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Var(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_)
        | ExprKind::Call { .. }
        | ExprKind::CallParam { .. }
        | ExprKind::CallConst { .. }
        | ExprKind::Builtin { .. }
        | ExprKind::OpArg(_)
        | ExprKind::And(_)
        | ExprKind::Or(_)
        | ExprKind::If { .. }
        | ExprKind::Case { .. }
        | ExprKind::SetEnum(_)
        | ExprKind::Tuple(_)
        | ExprKind::Record(_)
        | ExprKind::RecordSet(_)
        | ExprKind::FuncSet { .. }
        | ExprKind::FuncApp { .. }
        | ExprKind::Dot { .. }
        | ExprKind::Product(_)
        | ExprKind::BoxAction { .. }
        | ExprKind::AngleAction { .. }
        | ExprKind::Fairness { .. } => children(expr)
            .into_iter()
            .find_map(|child| first(child, arity, bound)),
    }
}

/// `expr` itself, when it reads a slot of the current frame that `bound` does not hold.
fn local_read<'e>(expr: &'e Expr, arity: usize, bound: &[usize]) -> Option<UnboundRead<'e>> {
    let (ExprKind::Local(local)
    | ExprKind::CallParam { param: local, .. }
    | ExprKind::OpArg(OpRef::Param(local))) = &expr.kind
    else {
        return None;
    };
    if local.hops > 0 || bound.contains(&local.slot) {
        return None;
    }
    Some(if local.slot < arity {
        UnboundRead::Parameter(expr)
    } else {
        UnboundRead::Variable(expr)
    })
}

/// The first unbound read in `[base EXCEPT updates]`: an update's value reads `@` bound.
fn except<'e>(
    base: &'e Expr,
    updates: &'e [ExceptUpdate],
    arity: usize,
    bound: &mut Vec<usize>,
) -> Option<UnboundRead<'e>> {
    first(base, arity, bound).or_else(|| {
        updates.iter().find_map(|update| {
            let keys = update.path.iter().flat_map(|key| match key {
                ExceptKey::Apply(args) => args.as_slice(),
                ExceptKey::Field(_) => &[],
            });
            scoped(keys, [update.at], &update.value, arity, bound)
        })
    })
}

/// The first unbound read in `outside`, read before the binder binds `slots`, or else in `body`,
/// read with them bound.
fn scoped<'e>(
    outside: impl IntoIterator<Item = &'e Expr>,
    slots: impl IntoIterator<Item = usize>,
    body: &'e Expr,
    arity: usize,
    bound: &mut Vec<usize>,
) -> Option<UnboundRead<'e>> {
    if let Some(read) = outside
        .into_iter()
        .find_map(|expr| first(expr, arity, bound))
    {
        return Some(read);
    }
    let depth = bound.len();
    bound.extend(slots);
    let read = first(body, arity, bound);
    bound.truncate(depth);
    read
}

/// The slots a bound's pattern binds.
fn slots_of(pattern: &Pattern) -> &[usize] {
    match pattern {
        Pattern::Names(slots) | Pattern::Tuple(slots) => slots,
    }
}
