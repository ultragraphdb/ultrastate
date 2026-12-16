// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether the specification's own text gives the outbox's capacity, whatever the configuration
//! replaces.

use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};

use crate::TlaModel;
use crate::utils::bounded_seq;

/// Whether no definition the configuration replaces lies between the body of `name`, a set
/// `[node : Node, out : BSeq(Message, n)]`, and `n`, nor is read by `n`. The replacement of
/// `name` itself does not count. True when the specification defines no `name`.
pub(crate) fn is_written(model: &TlaModel, name: &str) -> bool {
    (model.module().definition(name))
        .and_then(|def| body(model, def))
        .is_none_or(|result| result_written(model, result))
}

/// The expression the definition `def` names.
fn body(model: &TlaModel, def: DefId) -> Option<&Expr> {
    match &model.module().spec().def(def).body {
        DefBody::Expr(body) => Some(body),
        DefBody::Function { .. } => None,
    }
}

/// The body of the definition without arguments `expr` calls, unless the configuration
/// replaces it or it is a standard one.
fn called<'m>(model: &'m TlaModel, expr: &Expr) -> Option<&'m Expr> {
    let ExprKind::Call { def, args, .. } = &expr.kind else {
        return None;
    };
    let written =
        args.is_empty() && !model.module().is_standard(*def) && model.override_of(*def).is_none();
    written.then(|| body(model, *def)).flatten()
}

/// [`is_written`], from the set `expr` of the step's results.
fn result_written(model: &TlaModel, expr: &Expr) -> bool {
    if let ExprKind::RecordSet(fields) = &expr.kind {
        return (fields.iter())
            .find(|(field, _)| field.as_str() == "out")
            .is_some_and(|(_, out)| outbox_written(model, out));
    }
    called(model, expr).is_some_and(|inner| result_written(model, inner))
}

/// [`is_written`], from the set `expr` of the outboxes.
fn outbox_written(model: &TlaModel, expr: &Expr) -> bool {
    if bounded_seq::is_call(model.module(), expr)
        && let ExprKind::Call { args, .. } = &expr.kind
    {
        return args.last().is_some_and(|n| count_written(model, n));
    }
    called(model, expr).is_some_and(|inner| outbox_written(model, inner))
}

/// [`is_written`], from the capacity `expr`, a constant.
fn count_written(model: &TlaModel, expr: &Expr) -> bool {
    if let ExprKind::Call { def, args, .. } = &expr.kind
        && model.module().is_standard(*def)
    {
        return args.iter().all(|arg| count_written(model, arg));
    }
    matches!(&expr.kind, ExprKind::Int(_) | ExprKind::Const(_))
        || called(model, expr).is_some_and(|inner| count_written(model, inner))
}
