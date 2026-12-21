// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Integers and intervals written over literals and integer constants, computed without `tla-rs`.

use tla_tools_resolve::{Expr, ExprKind, Scope};

use crate::{IntSet, TlaModel};

/// The integers of `expr` when it is `a..b` with `a` and `b` as [`constant_int`] reads them.
pub(crate) fn interval(model: &TlaModel, expr: &Expr) -> Option<IntSet> {
    let (name, args) = standard_call(model, expr)?;
    match (name, args) {
        ("..", [lo, hi]) => Some(IntSet::interval(
            constant_int(model, lo)?,
            constant_int(model, hi)?,
        )),
        _ => None,
    }
}

/// The value of `expr` when it is a literal, an integer constant, or `+`, `-` or `*` over such
/// expressions. `None` for any other expression, and for one that has a value outside `i32`,
/// which `tla-rs` does not hold, unless the model has sizes: then outside `i64`.
fn constant_int(model: &TlaModel, expr: &Expr) -> Option<i64> {
    let value = if let ExprKind::Int(value) = &expr.kind {
        *value
    } else if let ExprKind::Const(id) = &expr.kind {
        model.integer_constant(*id)?
    } else {
        match standard_call(model, expr)? {
            ("+", [a, b]) => constant_int(model, a)?.checked_add(constant_int(model, b)?)?,
            ("-", [a, b]) => constant_int(model, a)?.checked_sub(constant_int(model, b)?)?,
            ("*", [a, b]) => constant_int(model, a)?.checked_mul(constant_int(model, b)?)?,
            ("-.", [a]) => constant_int(model, a)?.checked_neg()?,
            _ => return None,
        }
    };
    let is_held = model.is_resized() || i32::try_from(value).is_ok();
    is_held.then_some(value)
}

/// The name and arguments of the standard operator `expr` applies, unless the configuration
/// replaces it.
fn standard_call<'e>(model: &'e TlaModel, expr: &'e Expr) -> Option<(&'e str, &'e [Expr])> {
    let ExprKind::Call {
        def,
        scope: Scope::Global,
        args,
    } = &expr.kind
    else {
        return None;
    };
    let module = model.module();
    let standard = module.is_standard(*def) && model.override_of(*def).is_none();
    standard.then(|| (module.definition_name(*def), args.as_slice()))
}
