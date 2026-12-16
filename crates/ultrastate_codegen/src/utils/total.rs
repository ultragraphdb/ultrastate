// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The expressions whose printed Rust reaches no helper's fallback, whatever its inputs: the
//! printer may compute one where the specification would not evaluate it.

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind, Scope};
use ultrastate_tla::TlaModule;

/// The standard operators whose printed Rust has no fallback; the printer refuses arithmetic
/// that may leave `i32`.
const OPERATORS: [&str; 10] = [
    "+",
    "-",
    "-.",
    "*",
    "<",
    ">",
    "\\leq",
    "\\geq",
    "Len",
    "Cardinality",
];

/// Whether `expr` is made of reads, literals, comparisons, sums, products, connectives, set
/// operations, `IF`s, the empty sequence, and calls of definitions made of those.
///
/// A `CHOOSE`, a function application, an `EXCEPT`, a record, a set of elements and a nonempty
/// sequence may run a fallback; a quantifier, a set filter and a set map loop.
pub(crate) fn is_total(module: &TlaModule, expr: &Expr) -> bool {
    total(module, expr, &mut Vec::new())
}

/// [`is_total`] for an expression in the bodies of `path`; a recursive definition is not total.
fn total(module: &TlaModule, expr: &Expr, path: &mut Vec<DefId>) -> bool {
    let mut all = |parts: &[Expr]| parts.iter().all(|part| total(module, part, path));
    match &expr.kind {
        ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_) => true,
        ExprKind::Tuple(items) => items.is_empty(),
        ExprKind::And(items) | ExprKind::Or(items) => all(items),
        ExprKind::Builtin { op, args } => has_no_fallback(*op) && all(args),
        ExprKind::Dot { record, .. } => total(module, record, path),
        ExprKind::If {
            cond,
            then,
            otherwise,
        } => [cond, then, otherwise]
            .into_iter()
            .all(|part| total(module, part, path)),
        ExprKind::Call { def, scope, args } => {
            all(args)
                && if module.is_standard(*def) {
                    OPERATORS.contains(&module.definition_name(*def))
                } else {
                    !matches!(scope, Scope::Instance { .. }) && total_body(module, *def, path)
                }
        }
        ExprKind::Case { .. }
        | ExprKind::Quant { .. }
        | ExprKind::SetMap { .. }
        | ExprKind::SetFilter { .. }
        | ExprKind::SetEnum(_)
        | ExprKind::Record(_)
        | ExprKind::Function { .. }
        | ExprKind::Choose { .. }
        | ExprKind::FuncApp { .. }
        | ExprKind::Except { .. }
        | ExprKind::Var(_)
        | ExprKind::CallParam { .. }
        | ExprKind::CallConst { .. }
        | ExprKind::OpArg(_)
        | ExprKind::UnboundedQuant { .. }
        | ExprKind::RecordSet(_)
        | ExprKind::FuncSet { .. }
        | ExprKind::Product(_)
        | ExprKind::BoxAction { .. }
        | ExprKind::AngleAction { .. }
        | ExprKind::Fairness { .. } => false,
    }
}

/// Whether the body of `def` is total.
fn total_body(module: &TlaModule, def: DefId, path: &mut Vec<DefId>) -> bool {
    let DefBody::Expr(body) = &module.spec().def(def).body else {
        return false;
    };
    if path.contains(&def) {
        return false;
    }
    path.push(def);
    let found = total(module, body, path);
    let _left = path.pop();
    found
}

/// Whether the printed operator `op` has no fallback.
fn has_no_fallback(op: Builtin) -> bool {
    [
        Builtin::Eq,
        Builtin::Neq,
        Builtin::Not,
        Builtin::Implies,
        Builtin::Equiv,
        Builtin::In,
        Builtin::NotIn,
        Builtin::SubsetEq,
        Builtin::Cup,
        Builtin::Cap,
        Builtin::SetMinus,
    ]
    .contains(&op)
}

#[cfg(test)]
#[path = "../../tests/utils/total_tests.rs"]
mod total_tests;
