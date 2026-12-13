// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

use std::collections::HashSet;

use tla_tools_resolve::{Builtin, DefBody, DefId, Expr, ExprKind};

use crate::{Refusal, SubsetError, TlaModule};

/// The tags carried twice within one of the unions `names`, which `\cup` builds from tagged
/// record sets and from definitions of such unions.
pub(super) fn duplicate_tags(module: &TlaModule, names: &[&str]) -> Vec<SubsetError> {
    let mut refusals = Vec::new();
    for name in names {
        let Some(def) = module.definition(name) else {
            continue;
        };
        let mut seen = HashSet::new();
        tags_of(module, def, &mut seen, &mut refusals, &mut Vec::new());
    }
    refusals
}

/// Collects the tags of the union `def`, refusing each one already in `seen`.
fn tags_of(
    module: &TlaModule,
    def: DefId,
    seen: &mut HashSet<String>,
    refusals: &mut Vec<SubsetError>,
    path: &mut Vec<DefId>,
) {
    if path.contains(&def) || module.is_standard(def) {
        return;
    }
    let DefBody::Expr(body) = &module.spec().def(def).body else {
        return;
    };
    path.push(def);
    let mut parts = Vec::new();
    flatten(body, &mut parts);
    for part in parts {
        if let ExprKind::Call {
            def: called, args, ..
        } = &part.kind
            && args.is_empty()
        {
            tags_of(module, *called, seen, refusals, path);
            continue;
        }
        let ExprKind::RecordSet(fields) = &part.kind else {
            continue;
        };
        let Some((_, tags)) = fields.iter().find(|(field, _)| field.as_str() == "tag") else {
            continue;
        };
        let ExprKind::SetEnum(items) = &tags.kind else {
            continue;
        };
        for item in items {
            let ExprKind::Str(tag) = &item.kind else {
                continue;
            };
            if !seen.insert(tag.as_str().to_owned()) {
                let location = module.location(module.spec().def(def).module, item.span.start);
                let refusal = Refusal::DuplicateTag(tag.as_str().to_owned());
                refusals.push(SubsetError::new(refusal, Some(location)));
            }
        }
    }
    let _done = path.pop();
}

/// The parts of the union `expr`, through nested `\cup`.
fn flatten<'e>(expr: &'e Expr, parts: &mut Vec<&'e Expr>) {
    if let ExprKind::Builtin {
        op: Builtin::Cup,
        args,
    } = &expr.kind
    {
        for arg in args {
            flatten(arg, parts);
        }
    } else {
        parts.push(expr);
    }
}
