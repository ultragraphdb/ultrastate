// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use tla_tools_resolve::{Builtin, DefId, Expr, VarId};

use super::{body, refuse_at, refuse_def};
use crate::utils::patterns::{binary, conjuncts, has_prime, variable};
use crate::{SubsetError, TlaModule};

/// Each variable with the value `Init`, the definition `init` of `module`, gives it, in
/// declaration order: `Init` is a conjunction of `x = value`, one for each variable.
pub(super) fn assignments<'m>(
    module: &'m TlaModule,
    init: DefId,
) -> Result<Vec<(VarId, &'m Expr)>, SubsetError> {
    let mut assigned: Vec<(VarId, &'m Expr)> = Vec::new();
    for conjunct in conjuncts(body(module, init)?) {
        let Some((var, value)) =
            binary(conjunct, Builtin::Eq).and_then(|(left, value)| Some((variable(left)?, value)))
        else {
            let what = "a conjunct of Init other than x = value: Init assigns each variable one \
                        value, so it admits one state";
            return Err(refuse_at(module, init, conjunct, what));
        };
        let name = module.spec().variables[var.index()].name.as_str();
        if assigned.iter().any(|(known, _)| *known == var) {
            let what = format!("the variable {name}, which Init assigns twice");
            return Err(refuse_at(module, init, conjunct, &what));
        }
        if has_prime(value) {
            let what = format!("the initial value of {name}, which primes a variable");
            return Err(refuse_at(module, init, value, &what));
        }
        assigned.push((var, value));
    }
    for (index, declaration) in module.spec().variables.iter().enumerate() {
        if !assigned.iter().any(|(var, _)| var.index() == index) {
            let what = format!(
                "the variable {}, which Init leaves unassigned",
                declaration.name
            );
            return Err(refuse_def(module, init, &what));
        }
    }
    assigned.sort_by_key(|(var, _)| var.index());
    Ok(assigned)
}
