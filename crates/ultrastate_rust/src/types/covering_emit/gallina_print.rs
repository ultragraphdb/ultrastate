// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Renders `AstTerm` expressions back to unambiguous Gallina text for `Covers.v` and `Take.v`.

use std::collections::BTreeMap;

use crate::AstTerm;

/// Renders `term` as Rocq-parseable Gallina with identifier substitutions in `renames`.
pub(super) fn render_gallina(term: &AstTerm, renames: &BTreeMap<String, String>) -> String {
    match term {
        AstTerm::Ident(name) => renames.get(name).cloned().unwrap_or_else(|| name.clone()),
        AstTerm::Int(n) => {
            if *n < 0 {
                format!("({n})")
            } else {
                n.to_string()
            }
        }
        AstTerm::BigInt(s) => {
            if s.starts_with('-') {
                format!("({s})")
            } else {
                s.clone()
            }
        }
        AstTerm::Bool(b) => {
            if *b {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        AstTerm::Sort(s) => s.clone(),
        AstTerm::Fix { name } => name.clone(),
        AstTerm::App {
            head,
            args,
            explicit_implicit,
        } => render_app(head, args, *explicit_implicit, renames),
        AstTerm::Fun { binders, body } => {
            let (bs, inner) = render_binders(binders, renames);
            format!("(fun {bs} => {})", render_gallina(body, &inner))
        }
        AstTerm::Forall { binders, body } => {
            let (bs, inner) = render_binders(binders, renames);
            format!("(forall {bs}, {})", render_gallina(body, &inner))
        }
        AstTerm::Let {
            name,
            ty,
            value,
            body,
        } => {
            let val_s = render_gallina(value, renames);
            let mut inner = renames.clone();
            let _rm = inner.remove(name);
            let ty_s = ty
                .as_ref()
                .map(|t| format!(" : {}", render_gallina(t, renames)))
                .unwrap_or_default();
            format!(
                "(let {name}{ty_s} := {val_s} in {})",
                render_gallina(body, &inner)
            )
        }
        AstTerm::Match {
            scrutinee,
            has_as,
            ret,
            branches,
        } => render_match(scrutinee, *has_as, ret.as_deref(), branches, renames),
    }
}

fn render_app(
    head: &AstTerm,
    args: &[crate::Arg],
    explicit_implicit: bool,
    renames: &BTreeMap<String, String>,
) -> String {
    let h = render_gallina(head, renames);
    let h = if explicit_implicit {
        format!("@{h}")
    } else {
        h
    };
    if args.is_empty() {
        h
    } else {
        let rendered: Vec<String> = args
            .iter()
            .map(|a| render_gallina(a.term(), renames))
            .collect();
        format!("({h} {})", rendered.join(" "))
    }
}

fn render_binders(
    binders: &[crate::Binder],
    renames: &BTreeMap<String, String>,
) -> (String, BTreeMap<String, String>) {
    let mut inner = renames.clone();
    let bs: Vec<String> = binders
        .iter()
        .map(|b| {
            let _rm = inner.remove(b.name());
            format!("({} : {})", b.name(), render_gallina(b.ty(), renames))
        })
        .collect();
    (bs.join(" "), inner)
}

fn render_match(
    scrutinee: &AstTerm,
    has_as: bool,
    ret: Option<&AstTerm>,
    branches: &[crate::MatchBranch],
    renames: &BTreeMap<String, String>,
) -> String {
    let scrut = render_gallina(scrutinee, renames);
    let ret_s = match (has_as, ret) {
        (false, Some(r)) => format!(" return {}", render_gallina(r, renames)),
        _ => String::new(),
    };
    let arms: Vec<String> = branches
        .iter()
        .map(|br| {
            let mut inner = renames.clone();
            for b in br.binders() {
                let _rm = inner.remove(b);
            }
            let pat = if br.binders().is_empty() {
                br.constructor().to_owned()
            } else {
                format!("{} {}", br.constructor(), br.binders().join(" "))
            };
            format!("| {pat} => {}", render_gallina(br.body(), &inner))
        })
        .collect();
    format!("(match {scrut}{ret_s} with {} end)", arms.join(" "))
}
