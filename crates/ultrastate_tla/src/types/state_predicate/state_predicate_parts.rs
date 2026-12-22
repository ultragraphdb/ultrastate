// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_ast::Quantifier;
use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind};

use crate::TlaModel;

/// A conjunct: its text, the predicate's body with this conjunct alone, and the bodies of the
/// definitions on the way to it, each with this conjunct alone.
pub(super) struct Part {
    pub(super) text: String,
    pub(super) expr: Expr,
    pub(super) bodies: Vec<(DefId, Expr)>,
}

/// The conjuncts of `expr`, written in the body of `ctx`; `path` holds the definitions on the way
/// to it.
pub(super) fn parts(model: &TlaModel, ctx: DefId, expr: &Expr, path: &mut Vec<DefId>) -> Vec<Part> {
    if let ExprKind::And(items)
    | ExprKind::Builtin {
        op: Builtin::And,
        args: items,
    } = &expr.kind
    {
        let each = items.iter();
        return each
            .flat_map(|item| parts(model, ctx, item, path))
            .collect();
    }
    if let ExprKind::Quant {
        quantifier,
        bounds,
        body,
    } = &expr.kind
        && *quantifier == Quantifier::Forall
    {
        return wrapped(parts(model, ctx, body, path), expr, |body| {
            ExprKind::Quant {
                quantifier: *quantifier,
                bounds: bounds.clone(),
                body: Box::new(body),
            }
        });
    }
    if let ExprKind::Builtin {
        op: Builtin::Implies,
        args,
    } = &expr.kind
        && let [condition, body] = args.as_slice()
    {
        return wrapped(parts(model, ctx, body, path), expr, |body| {
            ExprKind::Builtin {
                op: Builtin::Implies,
                args: vec![condition.clone(), body],
            }
        });
    }
    if let ExprKind::Call { def, .. } = &expr.kind
        && let Some(found) = parts_of_definition(model, *def, expr, path)
    {
        return found;
    }
    let text = model.module().written(ctx, expr).unwrap_or_default();
    vec![Part {
        text: text.split_whitespace().collect::<Vec<_>>().join(" "),
        expr: expr.clone(),
        bodies: Vec::new(),
    }]
}

/// The parts of the body of `def`, which `call` applies, if it has more than one.
fn parts_of_definition(
    model: &TlaModel,
    def: DefId,
    call: &Expr,
    path: &mut Vec<DefId>,
) -> Option<Vec<Part>> {
    let module = model.module();
    if module.is_standard(def) || path.contains(&def) || model.override_of(def).is_some() {
        return None;
    }
    let DefBody::Expr(body) = &module.spec().def(def).body else {
        return None;
    };
    path.push(def);
    let mut found = parts(model, def, body, path);
    let _done = path.pop();
    for part in &mut found {
        let alone = std::mem::replace(&mut part.expr, call.clone());
        part.bodies.push((def, alone));
    }
    (found.len() > 1).then_some(found)
}

/// `parts` with `around` put around each, in the place of `whole`.
fn wrapped(parts: Vec<Part>, whole: &Expr, around: impl Fn(Expr) -> ExprKind) -> Vec<Part> {
    parts
        .into_iter()
        .map(|part| Part {
            expr: Expr {
                kind: around(part.expr),
                ..whole.clone()
            },
            ..part
        })
        .collect()
}
