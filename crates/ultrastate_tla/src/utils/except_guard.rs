// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The copy of a specification the obligations evaluate: each `EXCEPT` fails where an update's
//! key lies outside the domain of the function or sequence it updates, which `tla-rs`, as TLC,
//! leaves unchanged.
//!
//! `[b EXCEPT u1, ..., un]` becomes `[(CHOOSE x \in {b} : P) EXCEPT u1, ..., un]`, where `P`
//! applies `x` along the path of each update with a key, `x[k].f = x[k].f`: the application
//! fails outside the domain, and `P` holds otherwise. `x` takes a fresh slot of the
//! definition's frame, so `b` is evaluated once. An `EXCEPT` updates the value its earlier
//! updates leave; an update whose path may extend an earlier one's, as `![1][2]` after `![1]`,
//! starts a new `EXCEPT` around the earlier ones, so each probe sees the value it updates.

use tla_tools_resolve::{
    Builtin, DefBody, ExceptKey, ExceptUpdate, Expr, ExprKind, Local, Pattern, Spec,
};

use crate::utils::tree::children_mut;

/// `spec` with every `EXCEPT` of every definition guarded.
pub(crate) fn guarded(spec: &Spec) -> Spec {
    let mut copy = spec.clone();
    for def in &mut copy.defs {
        let mut next = def.frame_size;
        match &mut def.body {
            DefBody::Expr(body) => guard(body, &mut next),
            DefBody::Function { bounds, body } => {
                for bound in bounds {
                    guard(&mut bound.set, &mut next);
                }
                guard(body, &mut next);
            }
        }
        def.frame_size = next;
    }
    copy
}

/// Guards every `EXCEPT` in `expr`, the innermost first, taking slots from `next` on.
fn guard(expr: &mut Expr, next: &mut usize) {
    for child in children_mut(expr) {
        guard(child, next);
    }
    let span = expr.span;
    let ExprKind::Except { base, updates } = &mut expr.kind else {
        return;
    };
    if !updates.iter().any(has_key) {
        return;
    }
    let mut current = std::mem::replace(base.as_mut(), Expr::new(ExprKind::Bool(true), span));
    let mut group: Vec<ExceptUpdate> = Vec::new();
    for update in std::mem::take(updates) {
        if group
            .iter()
            .any(|earlier| may_extend(&earlier.path, &update.path))
        {
            current = probed(current, std::mem::take(&mut group), next);
        }
        group.push(update);
    }
    *expr = probed(current, group, next);
}

/// `[(CHOOSE x \in {base} : P) EXCEPT group]`, with `x` in slot `next`; `[base EXCEPT group]`
/// when no update of `group` has a key.
fn probed(base: Expr, group: Vec<ExceptUpdate>, next: &mut usize) -> Expr {
    let span = base.span;
    let base = if group.iter().any(has_key) {
        let slot = *next;
        *next += 1;
        let x = Expr::new(ExprKind::Local(Local { hops: 0, slot }), span);
        let probes = group
            .iter()
            .filter(|update| has_key(update))
            .map(|update| {
                let at = applied(&x, &update.path);
                let args = vec![at.clone(), at];
                Expr::new(
                    ExprKind::Builtin {
                        op: Builtin::Eq,
                        args,
                    },
                    span,
                )
            })
            .collect();
        let set = Expr::new(ExprKind::SetEnum(vec![base]), span);
        Expr::new(
            ExprKind::Choose {
                pattern: Pattern::Names(vec![slot]),
                set: Some(Box::new(set)),
                body: Box::new(Expr::new(ExprKind::And(probes), span)),
            },
            span,
        )
    } else {
        base
    };
    Expr::new(
        ExprKind::Except {
            base: Box::new(base),
            updates: group,
        },
        span,
    )
}

/// Whether `update`'s path applies a function or a sequence.
fn has_key(update: &ExceptUpdate) -> bool {
    update
        .path
        .iter()
        .any(|key| matches!(key, ExceptKey::Apply(_)))
}

/// Whether the update at `earlier` may replace a value the path `later` passes through: it is
/// shorter, and each of its keys may equal `later`'s, a field the same field and an application
/// any application.
fn may_extend(earlier: &[ExceptKey], later: &[ExceptKey]) -> bool {
    earlier.len() < later.len()
        && earlier.iter().zip(later).all(|pair| match pair {
            (ExceptKey::Field(a), ExceptKey::Field(b)) => a == b,
            (ExceptKey::Apply(_), ExceptKey::Apply(_)) => true,
            (ExceptKey::Field(_), ExceptKey::Apply(_))
            | (ExceptKey::Apply(_), ExceptKey::Field(_)) => false,
        })
}

/// `x` applied along `path`: `x.f` for a field, `x[k]` for a key.
fn applied(x: &Expr, path: &[ExceptKey]) -> Expr {
    path.iter().fold(x.clone(), |value, key| {
        let kind = match key {
            ExceptKey::Field(field) => ExprKind::Dot {
                record: Box::new(value),
                field: *field,
            },
            ExceptKey::Apply(args) => ExprKind::FuncApp {
                func: Box::new(value),
                args: args.clone(),
            },
        };
        Expr::new(kind, x.span)
    })
}
