// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether an expression can be evaluated without the frame it is written in.

use tla_tools_resolve::{Expr, ExprKind, Scope};

/// Whether `expr` reads only literals, constants and module-level definitions: no state
/// variable, no local, no parameter and no `LET` definition. `tla-rs` then evaluates it in the
/// frame of its definition with no argument bound. An expression that binds a variable of its
/// own, as a quantifier or a set filter does, reads a local and is not closed.
pub(crate) fn is_closed(expr: &Expr) -> bool {
    let all = |items: &[Expr]| items.iter().all(is_closed);
    match &expr.kind {
        ExprKind::Bool(_) | ExprKind::Int(_) | ExprKind::Str(_) | ExprKind::Const(_) => true,
        ExprKind::Call { scope, args, .. } => matches!(scope, Scope::Global) && all(args),
        ExprKind::CallConst { args, .. }
        | ExprKind::Builtin { args, .. }
        | ExprKind::And(args)
        | ExprKind::Or(args)
        | ExprKind::SetEnum(args)
        | ExprKind::Tuple(args)
        | ExprKind::Product(args) => all(args),
        ExprKind::If {
            cond,
            then,
            otherwise,
        } => is_closed(cond) && is_closed(then) && is_closed(otherwise),
        ExprKind::Case { arms, other } => {
            arms.iter().all(|(c, b)| is_closed(c) && is_closed(b))
                && other.as_deref().is_none_or(is_closed)
        }
        ExprKind::Record(fields) | ExprKind::RecordSet(fields) => {
            fields.iter().all(|(_, value)| is_closed(value))
        }
        ExprKind::FuncSet { domain, range } => is_closed(domain) && is_closed(range),
        ExprKind::FuncApp { func, args } => is_closed(func) && all(args),
        ExprKind::Dot { record, .. } => is_closed(record),
        ExprKind::Var(_)
        | ExprKind::Local(_)
        | ExprKind::CallParam { .. }
        | ExprKind::OpArg(_)
        | ExprKind::Quant { .. }
        | ExprKind::UnboundedQuant { .. }
        | ExprKind::Choose { .. }
        | ExprKind::SetFilter { .. }
        | ExprKind::SetMap { .. }
        | ExprKind::Function { .. }
        | ExprKind::Except { .. }
        | ExprKind::BoxAction { .. }
        | ExprKind::AngleAction { .. }
        | ExprKind::Fairness { .. } => false,
    }
}
