// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! The definitions reached from others.

use std::collections::HashSet;

use tla_tools_eval::ConstBinding;
use tla_tools_resolve::{DefBody, DefId, Expr, ExprKind};

use crate::TlaModel;
use crate::utils::tree::children;

/// The definitions the bodies of `roots` reach, those and the definitions the configuration
/// replaces them with included, outside the standard modules.
pub(crate) fn reached(model: &TlaModel, roots: &[&str]) -> HashSet<DefId> {
    let module = model.module();
    let mut open: Vec<DefId> = (roots.iter())
        .filter_map(|name| module.definition(name))
        .collect();
    let mut found = HashSet::new();
    while let Some(def) = open.pop() {
        if module.is_standard(def) || !found.insert(def) {
            continue;
        }
        if let Some(ConstBinding::Def(target)) = model.override_of(def) {
            open.push(*target);
        }
        match &module.spec().def(def).body {
            DefBody::Expr(body) => calls(body, &mut open),
            DefBody::Function { bounds, body } => {
                bounds.iter().for_each(|bound| calls(&bound.set, &mut open));
                calls(body, &mut open);
            }
        }
    }
    found
}

/// Adds the definitions `expr` calls to `out`.
fn calls(expr: &Expr, out: &mut Vec<DefId>) {
    if let ExprKind::Call { def, .. } = &expr.kind {
        out.push(*def);
    }
    for part in children(expr) {
        calls(part, out);
    }
}
