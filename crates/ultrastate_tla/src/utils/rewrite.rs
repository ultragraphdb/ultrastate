// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls of a step arm that the obligations abstract by their results, and the rewrite of a
//! cloned tree that replaces them by frame slots.

use tla_tools_resolve::{DefId, Expr, ExprKind, Local, Spec};

use crate::utils::read_set::{ReadSet, is_standard};
use crate::utils::tree::{children, children_mut};

/// Whether `expr` is `Step`'s first parameter, `s`, read in `Step`'s own frame.
pub(crate) fn is_s(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Local(Local { hops: 0, slot: 0 }))
}

/// The outermost calls in `expr`, written in the body of `Step(s, e)`, whose only arguments are
/// `s` and whose callee reads fields of `s` without reading it whole or returning it: one call
/// per callee, the first written.
pub(crate) fn candidates<'e>(spec: &Spec, expr: &'e Expr) -> Vec<(DefId, &'e Expr)> {
    let mut found = Vec::new();
    collect(spec, expr, &mut found);
    found
}

fn collect<'e>(spec: &Spec, expr: &'e Expr, found: &mut Vec<(DefId, &'e Expr)>) {
    if let ExprKind::Call { def, args, .. } = &expr.kind
        && !is_standard(spec, *def)
        && !args.is_empty()
        && args.iter().all(is_s)
    {
        let reads = ReadSet::of(spec, expr);
        if !reads.fields.is_empty() && !reads.whole && !reads.passes {
            if !found.iter().any(|(known, _)| known == def) {
                found.push((*def, expr));
            }
            return;
        }
    }
    for child in children(expr) {
        collect(spec, child, found);
    }
}

/// Replaces in `expr` every call of a definition of `slots` whose arguments are all `s` by
/// slot `slot` of `Step`'s frame, the slot listed beside the definition.
pub(crate) fn replace_calls(expr: &mut Expr, slots: &[(DefId, usize)]) {
    if let ExprKind::Call { def, args, .. } = &expr.kind
        && !args.is_empty()
        && args.iter().all(is_s)
        && let Some((_, slot)) = slots.iter().find(|(known, _)| known == def)
    {
        expr.kind = ExprKind::Local(Local {
            hops: 0,
            slot: *slot,
        });
        return;
    }
    for child in children_mut(expr) {
        replace_calls(child, slots);
    }
}
