// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The reads of a resized constant, which `tla-rs` does not evaluate.

use std::collections::HashSet;

use tla_tools_eval::ConstBinding;
use tla_tools_resolve::{ConstId, DefBody, DefId, Expr, ExprKind, OpRef, Scope};

use crate::TlaModel;
use crate::utils::tree::children;

/// Refuses the evaluation of the definition `def` in `model` when it reads a resized constant.
pub(crate) fn refuse_definition(model: &TlaModel, def: DefId) -> Result<(), String> {
    find(model, vec![Part::Def(def)]).map_or(Ok(()), |read| Err(refusal(&read)))
}

/// Refuses the evaluation of `expr`, written in the definition `ctx`, when it reads a resized
/// constant.
pub(crate) fn refuse(model: &TlaModel, ctx: DefId, expr: &Expr) -> Result<(), String> {
    find(model, vec![Part::Expr(ctx, expr)]).map_or(Ok(()), |read| Err(refusal(&read)))
}

/// Where the definition `def` of `model`, or one it reaches, reads a resized constant.
pub(crate) fn find_in_definition(model: &TlaModel, def: DefId) -> Option<String> {
    find(model, vec![Part::Def(def)])
}

/// The refusal to evaluate what does `read`.
fn refusal(read: &str) -> String {
    format!(
        "{read}: only a set written a..b over literals and constants takes a size, any other \
         tla-rs would evaluate at the model's"
    )
}

/// What a read is looked for in: a definition, or an expression written in one.
enum Part<'m> {
    Def(DefId),
    Expr(DefId, &'m Expr),
}

/// The first read of a resized constant in the parts `open` or a definition they reach, naming the
/// constant and where it is read.
fn find<'m>(model: &'m TlaModel, mut open: Vec<Part<'m>>) -> Option<String> {
    if !model.is_resized() {
        return None;
    }
    let module = model.module();
    let mut seen = HashSet::new();
    while let Some(part) = open.pop() {
        let (ctx, expr) = match part {
            Part::Expr(ctx, expr) => (ctx, expr),
            Part::Def(def) => {
                if module.is_standard(def) || !seen.insert(def) {
                    continue;
                }
                match model.override_of(def) {
                    Some(ConstBinding::Def(target)) => open.push(Part::Def(*target)),
                    Some(ConstBinding::Value(_) | ConstBinding::Table(_)) | None => {}
                }
                match &module.spec().def(def).body {
                    DefBody::Expr(body) => open.push(Part::Expr(def, body)),
                    DefBody::Function { bounds, body } => {
                        open.extend(bounds.iter().map(|bound| Part::Expr(def, &bound.set)));
                        open.push(Part::Expr(def, body));
                    }
                }
                continue;
            }
        };
        if let Some(id) = constant(expr) {
            if model.resized(id).is_some() {
                let name = model.constants().get(id.index()).map_or("", |c| c.name());
                return Some(format!(
                    "it reads the constant {name} at {}, which --sizes resizes",
                    module.expr_location(ctx, expr)
                ));
            }
            if let Some(ConstBinding::Def(target)) = model.binding(id) {
                open.push(Part::Def(*target));
            }
        }
        if let ExprKind::Call { def, .. } | ExprKind::OpArg(OpRef::Def { def, .. }) = &expr.kind {
            open.push(Part::Def(*def));
        }
        if let ExprKind::Call { scope, .. } | ExprKind::OpArg(OpRef::Def { scope, .. }) = &expr.kind
        {
            open.extend(
                instance_args(scope)
                    .into_iter()
                    .map(|arg| Part::Expr(ctx, arg)),
            );
        }
        // The last pushed is taken first, so the parts are looked at in the order written.
        let parts = children(expr).into_iter().rev();
        open.extend(parts.map(|child| Part::Expr(ctx, child)));
    }
    None
}

/// The constant `expr` reads or applies itself.
fn constant(expr: &Expr) -> Option<ConstId> {
    if let ExprKind::Const(id)
    | ExprKind::CallConst { id, .. }
    | ExprKind::OpArg(OpRef::Const(id)) = &expr.kind
    {
        Some(*id)
    } else {
        None
    }
}

/// The arguments of the parameterized instances `scope` lies in.
fn instance_args(scope: &Scope) -> Vec<&Expr> {
    let mut found = Vec::new();
    let mut at = scope;
    while let Scope::Instance { parent, args } = at {
        found.extend(args);
        at = parent;
    }
    found
}
