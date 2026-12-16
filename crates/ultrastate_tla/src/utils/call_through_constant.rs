// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The calls of a definition replaced by applications of a constant function.

use tla_tools_resolve::{ConstId, Declaration, DefBody, DefId, Expr, ExprKind, Scope, Spec};
use tla_tools_value::Symbol;

use crate::utils::tree::children_mut;

/// The name of the constant [`call_through_constant`] declares, which no module can write.
const NAME: &str = "Step computed once";

/// `spec` with one more constant, the last, and every call `def(a, b)` of the module-level
/// definition `def` of two parameters replaced by the constant applied to `<<a, b>>`; `None` if
/// nothing calls `def` so. The definitions keep their places, and `def` its body.
pub(crate) fn call_through_constant(spec: &Spec, def: DefId) -> Option<Spec> {
    let mut rewritten = spec.clone();
    let constant = ConstId(u32::try_from(spec.constants.len()).ok()?);
    let mut replaced = 0;
    for info in &mut rewritten.defs {
        match &mut info.body {
            DefBody::Expr(body) => replaced += replace(body, def, constant),
            DefBody::Function { bounds, body } => {
                for bound in bounds {
                    replaced += replace(&mut bound.set, def, constant);
                }
                replaced += replace(body, def, constant);
            }
        }
    }
    let info = spec.def(def);
    rewritten.constants.push(Declaration {
        name: Symbol::intern(NAME),
        arity: 0,
        module: info.module,
        span: info.span,
    });
    (replaced > 0).then_some(rewritten)
}

/// Replaces the calls of `def` in `expr`, those in the arguments of a call included: how many.
fn replace(expr: &mut Expr, def: DefId, constant: ConstId) -> usize {
    let inner: usize = (children_mut(expr).into_iter())
        .map(|child| replace(child, def, constant))
        .sum();
    let span = expr.span;
    if let ExprKind::Call {
        def: called,
        scope: Scope::Global,
        args,
    } = &mut expr.kind
        && *called == def
        && args.len() == 2
    {
        let pair = Expr::new(ExprKind::Tuple(std::mem::take(args)), span);
        expr.kind = ExprKind::FuncApp {
            func: Box::new(Expr::new(ExprKind::Const(constant), span)),
            args: vec![pair],
        };
        return inner + 1;
    }
    inner
}
