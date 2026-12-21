// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The direct subexpressions of a resolved expression, shared and mutable.

use tla_tools_resolve::{ExceptKey, ExceptUpdate, Expr, ExprKind};

/// The direct subexpressions of `expr`, in the order they are written.
#[must_use]
pub fn children(expr: &Expr) -> Vec<&Expr> {
    let mut out: Vec<&Expr> = Vec::new();
    match &expr.kind {
        ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Var(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_)
        | ExprKind::OpArg(_) => {}
        ExprKind::Call { args, .. }
        | ExprKind::CallParam { args, .. }
        | ExprKind::CallConst { args, .. }
        | ExprKind::Builtin { args, .. }
        | ExprKind::And(args)
        | ExprKind::Or(args)
        | ExprKind::SetEnum(args)
        | ExprKind::Tuple(args)
        | ExprKind::Product(args) => out.extend(args),
        ExprKind::If {
            cond,
            then,
            otherwise,
        } => out.extend([&**cond, &**then, &**otherwise]),
        ExprKind::Case { arms, other } => {
            out.extend(arms.iter().flat_map(|(guard, value)| [guard, value]));
            out.extend(other.as_deref());
        }
        ExprKind::Quant { bounds, body, .. }
        | ExprKind::SetMap { bounds, body }
        | ExprKind::Function { bounds, body } => {
            out.extend(bounds.iter().map(|bound| &bound.set));
            out.push(body);
        }
        ExprKind::UnboundedQuant { body, .. } => out.push(body),
        ExprKind::Choose { set, body, .. } => {
            out.extend(set.as_deref().into_iter().chain([&**body]))
        }
        ExprKind::SetFilter { bound, pred } => out.extend([&bound.set, &**pred]),
        ExprKind::Record(fields) | ExprKind::RecordSet(fields) => {
            out.extend(fields.iter().map(|(_, value)| value));
        }
        ExprKind::FuncSet {
            domain: first,
            range: second,
        }
        | ExprKind::BoxAction {
            action: first,
            sub: second,
        }
        | ExprKind::AngleAction {
            action: first,
            sub: second,
        }
        | ExprKind::Fairness {
            sub: first,
            action: second,
            ..
        } => out.extend([&**first, &**second]),
        ExprKind::FuncApp { func, args } => out.extend(std::iter::once(&**func).chain(args)),
        ExprKind::Dot { record, .. } => out.push(record),
        ExprKind::Except { base, updates } => {
            out.push(base);
            updates
                .iter()
                .for_each(|update| except_children(update, &mut out));
        }
    }
    out
}

/// The subexpressions of an `EXCEPT` update: the arguments of its path, then its value.
fn except_children<'e>(update: &'e ExceptUpdate, out: &mut Vec<&'e Expr>) {
    for key in &update.path {
        match key {
            ExceptKey::Apply(args) => out.extend(args),
            ExceptKey::Field(_) => {}
        }
    }
    out.push(&update.value);
}

/// The direct subexpressions of `expr`, mutable, in the order they are written.
pub(crate) fn children_mut(expr: &mut Expr) -> Vec<&mut Expr> {
    let mut out: Vec<&mut Expr> = Vec::new();
    match &mut expr.kind {
        ExprKind::Bool(_)
        | ExprKind::Int(_)
        | ExprKind::Str(_)
        | ExprKind::Var(_)
        | ExprKind::Const(_)
        | ExprKind::Local(_)
        | ExprKind::OpArg(_) => {}
        ExprKind::Call { args, .. }
        | ExprKind::CallParam { args, .. }
        | ExprKind::CallConst { args, .. }
        | ExprKind::Builtin { args, .. }
        | ExprKind::And(args)
        | ExprKind::Or(args)
        | ExprKind::SetEnum(args)
        | ExprKind::Tuple(args)
        | ExprKind::Product(args) => out.extend(args.iter_mut()),
        ExprKind::If {
            cond,
            then,
            otherwise,
        } => out.extend([&mut **cond, &mut **then, &mut **otherwise]),
        ExprKind::Case { arms, other } => {
            out.extend(arms.iter_mut().flat_map(|(guard, value)| [guard, value]));
            out.extend(other.as_deref_mut());
        }
        ExprKind::Quant { bounds, body, .. }
        | ExprKind::SetMap { bounds, body }
        | ExprKind::Function { bounds, body } => {
            out.extend(bounds.iter_mut().map(|bound| &mut bound.set));
            out.push(body);
        }
        ExprKind::UnboundedQuant { body, .. } => out.push(body),
        ExprKind::Choose { set, body, .. } => {
            out.extend(set.as_deref_mut().into_iter().chain([&mut **body]));
        }
        ExprKind::SetFilter { bound, pred } => out.extend([&mut bound.set, &mut **pred]),
        ExprKind::Record(fields) | ExprKind::RecordSet(fields) => {
            out.extend(fields.iter_mut().map(|(_, value)| value));
        }
        ExprKind::FuncSet {
            domain: first,
            range: second,
        }
        | ExprKind::BoxAction {
            action: first,
            sub: second,
        }
        | ExprKind::AngleAction {
            action: first,
            sub: second,
        }
        | ExprKind::Fairness {
            sub: first,
            action: second,
            ..
        } => out.extend([&mut **first, &mut **second]),
        ExprKind::FuncApp { func, args } => {
            out.extend(std::iter::once(&mut **func).chain(args.iter_mut()));
        }
        ExprKind::Dot { record, .. } => out.push(record),
        ExprKind::Except { base, updates } => {
            out.push(base);
            updates
                .iter_mut()
                .for_each(|update| except_children_mut(update, &mut out));
        }
    }
    out
}

/// The subexpressions of an `EXCEPT` update, mutable: the arguments of its path, then its value.
fn except_children_mut<'e>(update: &'e mut ExceptUpdate, out: &mut Vec<&'e mut Expr>) {
    for key in &mut update.path {
        match key {
            ExceptKey::Apply(args) => out.extend(args.iter_mut()),
            ExceptKey::Field(_) => {}
        }
    }
    out.push(&mut update.value);
}
