// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Whether an expression reads a frame around the definition it is written in.

use tla_tools_resolve::{Expr, ExprKind, OpRef, Scope};

use crate::utils::tree::children;

/// Whether `expr` reads a frame around the one of the definition it is written in: a parameter
/// or bound variable one or more frames up, or a definition that captures a frame, as a `LET`
/// definition, a `LAMBDA` and an operator of a parameterized `INSTANCE` do. `tla-rs` evaluates
/// any other expression in a frame of its definition with no parent.
pub(crate) fn reads_outside(expr: &Expr) -> bool {
    let reads = if let ExprKind::Local(local)
    | ExprKind::CallParam { param: local, .. }
    | ExprKind::OpArg(OpRef::Param(local)) = &expr.kind
    {
        local.hops > 0
    } else if let ExprKind::Call { scope, .. } | ExprKind::OpArg(OpRef::Def { scope, .. }) =
        &expr.kind
    {
        !matches!(scope, Scope::Global)
    } else {
        false
    };
    reads || children(expr).into_iter().any(reads_outside)
}
