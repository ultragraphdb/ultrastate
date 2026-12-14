// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Matchers of the expression shapes a cluster specification is read by.

use tla_tools_resolve::{Bound, Builtin, DefId, Expr, ExprKind, Local, Pattern, Scope, VarId};

use crate::utils::tree::children;

/// The conjuncts of `expr`: the items of a bulleted or infix conjunction, or `expr` alone.
pub(crate) fn conjuncts(expr: &Expr) -> Vec<&Expr> {
    if let ExprKind::And(items)
    | ExprKind::Builtin {
        op: Builtin::And,
        args: items,
    } = &expr.kind
    {
        items.iter().collect()
    } else {
        vec![expr]
    }
}

/// The disjuncts of `expr`: the items of a bulleted or infix disjunction, or `expr` alone.
pub(crate) fn disjuncts(expr: &Expr) -> Vec<&Expr> {
    if let ExprKind::Or(items)
    | ExprKind::Builtin {
        op: Builtin::Or,
        args: items,
    } = &expr.kind
    {
        items.iter().collect()
    } else {
        vec![expr]
    }
}

/// The two arguments of `expr` when it applies `op`.
pub(crate) fn binary(expr: &Expr, op: Builtin) -> Option<(&Expr, &Expr)> {
    if let ExprKind::Builtin { op: found, args } = &expr.kind
        && *found == op
        && let [a, b] = args.as_slice()
    {
        Some((a, b))
    } else {
        None
    }
}

/// The argument of `expr` when it applies the prefix operator `op`.
pub(crate) fn unary(expr: &Expr, op: Builtin) -> Option<&Expr> {
    if let ExprKind::Builtin { op: found, args } = &expr.kind
        && *found == op
        && let [a] = args.as_slice()
    {
        Some(a)
    } else {
        None
    }
}

/// The variable `expr` names.
pub(crate) fn variable(expr: &Expr) -> Option<VarId> {
    if let ExprKind::Var(var) = &expr.kind {
        Some(*var)
    } else {
        None
    }
}

/// Whether `expr` is the local `slot` of the frame `hops` up.
pub(crate) fn is_local(expr: &Expr, hops: usize, slot: usize) -> bool {
    expr.kind == ExprKind::Local(Local { hops, slot })
}

/// The slot of the current frame `expr` reads.
pub(crate) fn local_slot(expr: &Expr) -> Option<usize> {
    if let ExprKind::Local(Local { hops: 0, slot }) = &expr.kind {
        Some(*slot)
    } else {
        None
    }
}

/// The module-level definition `expr` applies, and its arguments.
pub(crate) fn global_call(expr: &Expr) -> Option<(DefId, &[Expr])> {
    if let ExprKind::Call {
        def,
        scope: Scope::Global,
        args,
    } = &expr.kind
    {
        Some((*def, args))
    } else {
        None
    }
}

/// The existential quantifier `\E x \in S : body` over one variable: the slot of `x`, `S` and
/// `body`.
pub(crate) fn exists_one(expr: &Expr) -> Option<(usize, &Expr, &Expr)> {
    let ExprKind::Quant {
        quantifier,
        bounds,
        body,
    } = &expr.kind
    else {
        return None;
    };
    if format!("{quantifier:?}") != "Exists" {
        return None;
    }
    if let [
        Bound {
            pattern: Pattern::Names(slots),
            set,
        },
    ] = bounds.as_slice()
        && let [slot] = slots.as_slice()
    {
        Some((*slot, set, body))
    } else {
        None
    }
}

/// The field `field` of `expr` when it is `record.field`: the record.
pub(crate) fn dot<'e>(expr: &'e Expr, field: &str) -> Option<&'e Expr> {
    if let ExprKind::Dot { record, field: f } = &expr.kind
        && f.as_str() == field
    {
        Some(record)
    } else {
        None
    }
}

/// Whether `expr` holds a primed expression or `UNCHANGED`, outside the definitions it calls.
pub(crate) fn has_prime(expr: &Expr) -> bool {
    let primes = matches!(
        expr.kind,
        ExprKind::Builtin {
            op: Builtin::Prime | Builtin::Unchanged,
            ..
        }
    );
    primes || children(expr).into_iter().any(has_prime)
}
