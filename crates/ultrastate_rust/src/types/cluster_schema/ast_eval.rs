// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! AST matching and constant evaluation helpers for cluster schema analysis.

use std::collections::BTreeSet;

use super::histories::IndexPred;
use crate::{AstTerm, Binder, CoreDomains, PrintedCluster, PrintedDef, PrintedSpec, RustGenError};

pub(super) const SPEC_PREFIX: &str = "Proof.Spec.";

pub(super) fn eval_dom_prop(
    place: &str,
    var: &str,
    prop: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<(i64, i64, IndexPred), RustGenError> {
    if let Some((lo_t, hi_t)) = as_and_pair(prop) {
        if let (Some((lo_e, AstTerm::Ident(v1))), Some((AstTerm::Ident(v2), hi_e))) =
            (as_z_le(lo_t), as_z_le(hi_t))
        {
            if v1 == var && v2 == var {
                if let (Some(lo), Some(hi)) = (
                    eval_const_z(lo_e, spec, cluster, domains),
                    eval_const_z(hi_e, spec, cluster, domains),
                ) {
                    let lo_sym = render_const_expr(lo_e).unwrap_or_else(|| lo.to_string());
                    let hi_sym = render_const_expr(hi_e).unwrap_or_else(|| hi.to_string());
                    return Ok((
                        lo,
                        hi,
                        IndexPred::Range {
                            lo: lo_sym,
                            hi: hi_sym,
                        },
                    ));
                }
            }
        }
    }
    if let AstTerm::App { head, args, .. } = prop {
        if let AstTerm::Ident(h) = head.as_ref() {
            if h.ends_with(".Member") || h == "Member" {
                if let Some(n_arg) = args.first() {
                    if let Some(n) = eval_const_z(n_arg.term(), spec, cluster, domains) {
                        let n_sym =
                            render_const_expr(n_arg.term()).unwrap_or_else(|| n.to_string());
                        return Ok((0, n - 1, IndexPred::Member(n_sym)));
                    }
                }
            }
            if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                if let Some(PrintedDef::Definition { body, .. }) =
                    cluster.spec_defs().get(short).or_else(|| spec.get(short))
                {
                    if let Some((lo, hi)) = eval_member_pred(body, spec, cluster, domains) {
                        return Ok((lo, hi, IndexPred::Named(short.to_owned())));
                    }
                }
            }
        }
    }
    Err(RustGenError::at(
        place,
        format!("unsupported index/element domain for `{var}`"),
    ))
}

pub(super) fn render_const_expr(term: &AstTerm) -> Option<String> {
    match term {
        AstTerm::Int(n) => Some(if *n < 0 {
            format!("({n})")
        } else {
            n.to_string()
        }),
        AstTerm::Ident(id) => Some(id.strip_prefix(SPEC_PREFIX).unwrap_or(id).to_owned()),
        AstTerm::App { head, args, .. } => {
            let AstTerm::Ident(h) = head.as_ref() else {
                return None;
            };
            if h.ends_with(".Z.sub") && args.len() >= 2 {
                let a = render_const_expr(args[args.len() - 2].term())?;
                let b = render_const_expr(args[args.len() - 1].term())?;
                return Some(format!("({a} - {b})"));
            }
            if h.ends_with(".Z.add") && args.len() >= 2 {
                let a = render_const_expr(args[args.len() - 2].term())?;
                let b = render_const_expr(args[args.len() - 1].term())?;
                return Some(format!("({a} + {b})"));
            }
            h.strip_prefix(SPEC_PREFIX).map(str::to_owned)
        }
        AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}

pub(super) fn eval_member_pred(
    body: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Option<(i64, i64)> {
    match body {
        AstTerm::App { head, args, .. } => {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h.ends_with(".Member") {
                    let n = eval_const_z(args.first()?.term(), spec, cluster, domains)?;
                    return Some((0, n - 1));
                }
                if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                    if let Some(PrintedDef::Definition { body: inner, .. }) =
                        cluster.spec_defs().get(short).or_else(|| spec.get(short))
                    {
                        return eval_member_pred(inner, spec, cluster, domains);
                    }
                }
            }
            None
        }
        AstTerm::Fun { body, .. } => eval_member_pred(body, spec, cluster, domains),
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Ident(_)
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}

pub(super) fn eval_const_z(
    term: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Option<i64> {
    match term {
        AstTerm::Int(n) => Some(*n),
        AstTerm::Ident(id) => {
            let short = id.strip_prefix(SPEC_PREFIX)?;
            domains.const_ints().get(short).copied()
        }
        AstTerm::App { head, args, .. } => {
            let AstTerm::Ident(h) = head.as_ref() else {
                return None;
            };
            if h.ends_with(".Z.sub") && args.len() >= 2 {
                let a = eval_const_z(args[args.len() - 2].term(), spec, cluster, domains)?;
                let b = eval_const_z(args[args.len() - 1].term(), spec, cluster, domains)?;
                return a.checked_sub(b);
            }
            if h.ends_with(".Z.add") && args.len() >= 2 {
                let a = eval_const_z(args[args.len() - 2].term(), spec, cluster, domains)?;
                let b = eval_const_z(args[args.len() - 1].term(), spec, cluster, domains)?;
                return a.checked_add(b);
            }
            if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                if let Some(v) = domains.const_ints().get(short) {
                    return Some(*v);
                }
                if let Some(PrintedDef::Definition { body, .. }) =
                    cluster.spec_defs().get(short).or_else(|| spec.get(short))
                {
                    return eval_const_z(body, spec, cluster, domains);
                }
            }
            None
        }
        AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}

pub(super) fn try_parse_le_pair(
    first: &AstTerm,
    second: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Option<(String, i64, i64)> {
    let (lo_e, AstTerm::Ident(v1)) = as_z_le(first)? else {
        return None;
    };
    let (AstTerm::Ident(v2), hi_e) = as_z_le(second)? else {
        return None;
    };
    if v1 != v2 {
        return None;
    }
    let lo = eval_const_z(lo_e, spec, cluster, domains)?;
    let hi = eval_const_z(hi_e, spec, cluster, domains)?;
    Some((v1.clone(), lo, hi))
}

pub(super) fn try_parse_len_le(
    prop: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Option<usize> {
    let (lhs, rhs) = as_z_le(prop)?;
    if let AstTerm::App { head, .. } = lhs {
        if let AstTerm::Ident(h) = head.as_ref() {
            if h.ends_with(".len") {
                let m = eval_const_z(rhs, spec, cluster, domains)?;
                return usize::try_from(m.max(0)).ok();
            }
        }
    }
    None
}

pub(super) fn as_z_le(term: &AstTerm) -> Option<(&AstTerm, &AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if let AstTerm::Ident(h) = head.as_ref() {
            if (h.ends_with(".Z.le") || h == "Z.le") && args.len() >= 2 {
                return Some((args[args.len() - 2].term(), args[args.len() - 1].term()));
            }
        }
    }
    None
}

pub(super) fn peel_fun(term: &AstTerm) -> (Vec<String>, &AstTerm) {
    let mut names = Vec::new();
    let mut cur = term;
    while let AstTerm::Fun { binders, body } = cur {
        names.extend(binders.iter().map(|b| b.name().to_owned()));
        cur = body;
    }
    (names, cur)
}

pub(super) fn peel_foralls(term: &AstTerm) -> (Vec<Binder>, &AstTerm) {
    let mut binders = Vec::new();
    let mut cur = term;
    while let AstTerm::Forall { binders: bs, body } = cur {
        binders.extend(bs.iter().cloned());
        cur = body;
    }
    (binders, cur)
}

pub(super) fn flatten_and(term: &AstTerm) -> Vec<&AstTerm> {
    let mut out = Vec::new();
    let mut cur = term;
    while let Some((lhs, rhs)) = as_and_pair(cur) {
        out.push(lhs);
        cur = rhs;
    }
    out.push(cur);
    out
}

pub(super) fn as_and_pair(term: &AstTerm) -> Option<(&AstTerm, &AstTerm)> {
    as_bin_app(term, "Corelib.Init.Logic.and")
}

pub(super) fn as_bin_app<'a>(
    term: &'a AstTerm,
    head_name: &str,
) -> Option<(&'a AstTerm, &'a AstTerm)> {
    if let AstTerm::App { head, args, .. } = term {
        if let AstTerm::Ident(h) = head.as_ref() {
            if h == head_name && args.len() >= 2 {
                return Some((args[args.len() - 2].term(), args[args.len() - 1].term()));
            }
        }
    }
    None
}

pub(super) fn ends_in_prop(term: &AstTerm) -> bool {
    let mut cur = term;
    while let AstTerm::Forall { body, .. } = cur {
        cur = body;
    }
    matches!(cur, AstTerm::Sort(s) if s == "Prop")
}

pub(super) fn contains_head_in(term: &AstTerm) -> bool {
    as_bin_app(term, "Stdlib.Lists.List.In").is_some()
}

pub(super) fn prop_has_exists_over_set(
    spec_defs: &PrintedSpec,
    name: &str,
    set_hist_names: &BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> bool {
    if !visited.insert(name.to_owned()) {
        return false;
    }
    let Some(PrintedDef::Definition { body, .. }) = spec_defs.get(name) else {
        return false;
    };
    term_has_exists_over_set(spec_defs, body, set_hist_names, visited)
}

fn term_has_exists_over_set(
    spec_defs: &PrintedSpec,
    term: &AstTerm,
    set_hist_names: &BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> bool {
    match term {
        AstTerm::App { head, args, .. } => {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "Corelib.Init.Logic.ex" {
                    if let Some(body) = args.last().map(|a| a.term()) {
                        if mentions_set_history(
                            spec_defs,
                            body,
                            set_hist_names,
                            &mut BTreeSet::new(),
                        ) {
                            return true;
                        }
                    }
                }
                if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                    if prop_has_exists_over_set(spec_defs, short, set_hist_names, visited) {
                        return true;
                    }
                }
            }
            term_has_exists_over_set(spec_defs, head, set_hist_names, visited)
                || args
                    .iter()
                    .any(|a| term_has_exists_over_set(spec_defs, a.term(), set_hist_names, visited))
        }
        AstTerm::Fun { body, .. } | AstTerm::Forall { body, .. } => {
            term_has_exists_over_set(spec_defs, body, set_hist_names, visited)
        }
        AstTerm::Let { value, body, .. } => {
            term_has_exists_over_set(spec_defs, value, set_hist_names, visited)
                || term_has_exists_over_set(spec_defs, body, set_hist_names, visited)
        }
        AstTerm::Match {
            scrutinee,
            branches,
            ..
        } => {
            term_has_exists_over_set(spec_defs, scrutinee, set_hist_names, visited)
                || branches
                    .iter()
                    .any(|b| term_has_exists_over_set(spec_defs, b.body(), set_hist_names, visited))
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => false,
    }
}

fn mentions_set_history(
    spec_defs: &PrintedSpec,
    term: &AstTerm,
    set_hist_names: &BTreeSet<String>,
    visited: &mut BTreeSet<String>,
) -> bool {
    let mut idents = Vec::new();
    term.collect_idents(&mut idents);
    for id in idents {
        if let Some(short) = id.strip_prefix(SPEC_PREFIX) {
            if set_hist_names.contains(short) {
                return true;
            }
            if visited.insert(short.to_owned()) {
                if let Some(PrintedDef::Definition { body, .. }) = spec_defs.get(short) {
                    if mentions_set_history(spec_defs, body, set_hist_names, visited) {
                        return true;
                    }
                }
            }
        }
    }
    false
}
