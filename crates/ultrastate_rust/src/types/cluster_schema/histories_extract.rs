// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Extraction of [`HistoryField`] entries from cluster `State`, `StateX`, `StateXOK`, `Take`,
//! `takeX`, and `initX`.

use super::ast_eval::{
    as_and_pair, as_bin_app, as_z_le, contains_head_in, ends_in_prop, eval_const_z, eval_dom_prop,
    flatten_and, peel_foralls, try_parse_le_pair, try_parse_len_le, SPEC_PREFIX,
};
use super::histories::{HistoryElem, HistoryField, HistoryIndex, HistoryKind, IndexPred};
use crate::{AstTerm, CoreDomains, PrintedCluster, PrintedDef, PrintedSpec, RustGenError};

pub(super) fn extract_histories(
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
    state_x_ok: &AstTerm,
    take_conjuncts: &[AstTerm],
    take_x_args: &[AstTerm],
    init_x_args: &[AstTerm],
) -> Result<Vec<HistoryField>, RustGenError> {
    let Some(PrintedDef::Record(state_rec)) = cluster.spec_defs().get("State") else {
        return Err(RustGenError::at("State", "missing `State` record"));
    };
    let Some(PrintedDef::Record(state_x_rec)) = cluster.exec_defs().get("StateX") else {
        return Err(RustGenError::at("StateX", "missing `StateX` record"));
    };
    let hist_count = state_rec.fields().len().saturating_sub(2);
    if state_x_rec.fields().len() != state_rec.fields().len() {
        return Err(RustGenError::at(
            "StateX",
            "`State` and `StateX` field counts differ",
        ));
    }
    let ok_conjuncts = flatten_and(state_x_ok);
    let mut ok_cursor = 2usize;
    let mut out = Vec::with_capacity(hist_count);
    for i in 0..hist_count {
        let sf = &state_rec.fields()[2 + i];
        let xf = &state_x_rec.fields()[2 + i];
        let ok_c = ok_conjuncts.get(ok_cursor).ok_or_else(|| {
            RustGenError::at("StateXOK", format!("missing conjunct for `{}`", xf.name()))
        })?;
        ok_cursor += 1;
        let ok_extra =
            if !ends_in_prop(sf.ty()) && try_parse_len_le(ok_c, spec, cluster, domains).is_some() {
                let next = ok_conjuncts.get(ok_cursor).copied();
                if next.is_some() {
                    ok_cursor += 1;
                }
                next
            } else {
                None
            };
        let take_c = take_conjuncts.get(3 + i).ok_or_else(|| {
            RustGenError::at("Take", format!("missing conjunct for `{}`", sf.name()))
        })?;
        let take_x_expr = take_x_args
            .get(2 + i)
            .ok_or_else(|| {
                RustGenError::at("takeX", format!("missing mkStateX arg for `{}`", xf.name()))
            })?
            .clone();
        let init_x_expr = init_x_args
            .get(2 + i)
            .ok_or_else(|| {
                RustGenError::at("initX", format!("missing mkStateX arg for `{}`", xf.name()))
            })?
            .clone();
        let (kind, take_binders, elem_binder, take_rhs) = parse_one_history(
            sf.name(),
            sf.ty(),
            ok_c,
            ok_extra,
            take_c,
            spec,
            cluster,
            domains,
        )?;
        out.push(HistoryField::new(
            sf.name().to_owned(),
            xf.name().to_owned(),
            kind,
            take_binders,
            elem_binder,
            take_rhs,
            take_x_expr,
            init_x_expr,
        ));
    }
    Ok(out)
}

#[expect(
    clippy::too_many_arguments,
    reason = "parses one history field from State, StateXOK (with optional split seq bound), and Take"
)]
fn parse_one_history(
    name: &str,
    field_ty: &AstTerm,
    ok_conj: &AstTerm,
    ok_extra: Option<&AstTerm>,
    take_conj: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<(HistoryKind, Vec<String>, Option<String>, AstTerm), RustGenError> {
    let is_set = ends_in_prop(field_ty);
    let (binders, body) = peel_foralls(take_conj);
    let (take_binders, elem_binder, take_rhs) = if is_set {
        let Some((_lhs, rhs)) = as_bin_app(body, "Corelib.Init.Logic.iff") else {
            return Err(RustGenError::at(
                name,
                "expected `iff` in `Take` conjunct for set history",
            ));
        };
        let idx_n = binders.len().saturating_sub(1);
        let tb = binders[..idx_n]
            .iter()
            .map(|b| b.name().to_owned())
            .collect();
        let eb = binders.last().map(|b| b.name().to_owned());
        (tb, eb, rhs.clone())
    } else {
        let Some((_lhs, rhs)) = as_bin_app(body, "Corelib.Init.Logic.eq") else {
            return Err(RustGenError::at(
                name,
                "expected `=` in `Take` conjunct for sequence history",
            ));
        };
        let tb = binders.iter().map(|b| b.name().to_owned()).collect();
        (tb, None, rhs.clone())
    };
    let kind = if is_set {
        let (indices, elem) = parse_set_ok(name, ok_conj, spec, cluster, domains)?;
        HistoryKind::Set { indices, elem }
    } else {
        let (indices, max_len, elem) =
            parse_seq_ok(name, ok_conj, ok_extra, spec, cluster, domains)?;
        HistoryKind::Seq {
            indices,
            max_len,
            elem,
        }
    };
    Ok((kind, take_binders, elem_binder, take_rhs))
}

fn parse_set_ok(
    name: &str,
    term: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<(Vec<HistoryIndex>, HistoryElem), RustGenError> {
    let (binders, body) = peel_foralls(term);
    let mut indices = Vec::new();
    let mut i = 0usize;
    while i + 1 < binders.len() {
        let bname = binders[i].name().to_owned();
        let hty = binders[i + 1].ty();
        if contains_head_in(hty) {
            break;
        }
        if let Ok((lo, hi, pred)) = eval_dom_prop(name, &bname, hty, spec, cluster, domains) {
            indices.push(HistoryIndex::new(bname, lo, hi, pred));
            i += 2;
        } else {
            break;
        }
    }
    let elem = parse_elem_from_binders(name, &binders[i..], body, spec, cluster, domains)?;
    Ok((indices, elem))
}

fn parse_seq_ok(
    name: &str,
    term: &AstTerm,
    extra: Option<&AstTerm>,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<(Vec<HistoryIndex>, usize, HistoryElem), RustGenError> {
    let (binders, body) = peel_foralls(term);
    let mut indices = Vec::new();
    let mut i = 0usize;
    while i + 1 < binders.len() {
        let bname = binders[i].name().to_owned();
        let hty = binders[i + 1].ty();
        if let Ok((lo, hi, pred)) = eval_dom_prop(name, &bname, hty, spec, cluster, domains) {
            indices.push(HistoryIndex::new(bname, lo, hi, pred));
            i += 2;
        } else {
            break;
        }
    }
    let mut parts = flatten_and(body);
    if let Some(ext) = extra {
        parts.extend(flatten_and(ext));
    }
    let (mut max_len, mut elem) = (None, None);
    for p in parts {
        if let Some(m) = try_parse_len_le(p, spec, cluster, domains) {
            max_len = Some(m);
        } else if matches!(p, AstTerm::Forall { .. }) {
            elem = Some(parse_elem_from_in_forall(name, p, spec, cluster, domains)?);
        }
    }
    let max_len = max_len
        .ok_or_else(|| RustGenError::at(name, "missing `len _ <= max` bound in `StateXOK`"))?;
    let elem = elem.ok_or_else(|| RustGenError::at(name, "missing element bound in `StateXOK`"))?;
    Ok((indices, max_len, elem))
}

fn parse_elem_from_in_forall(
    name: &str,
    term: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<HistoryElem, RustGenError> {
    let (binders, body) = peel_foralls(term);
    parse_elem_from_binders(name, &binders, body, spec, cluster, domains)
}

fn parse_elem_from_binders(
    name: &str,
    binders: &[crate::Binder],
    body: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<HistoryElem, RustGenError> {
    let Some((hyp, concl)) = binders.last().map(|b| (b.ty(), body)) else {
        return Err(RustGenError::at(
            name,
            "expected `forall ..., In _ _ -> ...` in `StateXOK`",
        ));
    };
    let Some((pat, _)) = as_bin_app(hyp, "Stdlib.Lists.List.In") else {
        return Err(RustGenError::at(
            name,
            format!("expected `List.In` hypothesis in `StateXOK` for `{name}`"),
        ));
    };
    let parts = flatten_and(concl);
    let mut leaves: Vec<(String, HistoryElem)> = Vec::new();
    let mut idx = 0usize;
    while idx < parts.len() {
        if idx + 1 < parts.len() {
            if let Some((v, lo, hi)) =
                try_parse_le_pair(parts[idx], parts[idx + 1], spec, cluster, domains)
            {
                leaves.push((
                    v,
                    HistoryElem::IntRange {
                        lo,
                        hi,
                        pred_name: None,
                    },
                ));
                idx += 2;
                continue;
            }
        }
        if let Some((var, elem)) = try_parse_elem_leaf(parts[idx], spec, cluster, domains) {
            leaves.push((var, elem));
        }
        idx += 1;
    }
    build_elem_from_pat(name, pat, &leaves)
        .map_err(|e| RustGenError::at(name, format!("{e} (concl={concl:?})")))
}

fn try_parse_elem_leaf(
    prop: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Option<(String, HistoryElem)> {
    if let AstTerm::App { head, args, .. } = prop {
        if let AstTerm::Ident(h) = head.as_ref() {
            if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                if let Some(rec) = short.strip_suffix("OK") {
                    if domains.record_fields(rec).is_some()
                        || matches!(cluster.spec_defs().get(rec), Some(PrintedDef::Record(_)))
                    {
                        if let Some(AstTerm::Ident(v)) = args.last().map(|a| a.term()) {
                            return Some((v.clone(), HistoryElem::Record(rec.to_owned())));
                        }
                    }
                }
            }
            if let Some(AstTerm::Ident(v)) = args.last().map(|a| a.term()) {
                if let Ok((lo, hi, pred)) = eval_dom_prop(h, v, prop, spec, cluster, domains) {
                    let pred_name = match pred {
                        IndexPred::Named(p) => Some(p),
                        IndexPred::Member(_) | IndexPred::Range { .. } => None,
                    };
                    return Some((v.clone(), HistoryElem::IntRange { lo, hi, pred_name }));
                }
            }
        }
    }
    if let Some((lo_term, hi_term)) = as_and_pair(prop) {
        if let (Some((lo_e, AstTerm::Ident(v1))), Some((AstTerm::Ident(v2), hi_e))) =
            (as_z_le(lo_term), as_z_le(hi_term))
        {
            if v1 == v2 {
                if let (Some(lo), Some(hi)) = (
                    eval_const_z(lo_e, spec, cluster, domains),
                    eval_const_z(hi_e, spec, cluster, domains),
                ) {
                    return Some((
                        v1.clone(),
                        HistoryElem::IntRange {
                            lo,
                            hi,
                            pred_name: None,
                        },
                    ));
                }
            }
        }
    }
    None
}

fn build_elem_from_pat(
    name: &str,
    pat: &AstTerm,
    leaves: &[(String, HistoryElem)],
) -> Result<HistoryElem, RustGenError> {
    if let AstTerm::Ident(v) = pat {
        return leaves
            .iter()
            .find(|(k, _)| k == v)
            .map(|(_, e)| e.clone())
            .ok_or_else(|| RustGenError::at(name, format!("no element domain for `{v}`")));
    }
    if let Some((a, b)) = as_bin_app(pat, "Corelib.Init.Datatypes.pair") {
        if let Some((x, y)) = as_bin_app(a, "Corelib.Init.Datatypes.pair") {
            return Ok(HistoryElem::Triple(
                Box::new(build_elem_from_pat(name, x, leaves)?),
                Box::new(build_elem_from_pat(name, y, leaves)?),
                Box::new(build_elem_from_pat(name, b, leaves)?),
            ));
        }
        return Ok(HistoryElem::Pair(
            Box::new(build_elem_from_pat(name, a, leaves)?),
            Box::new(build_elem_from_pat(name, b, leaves)?),
        ));
    }
    Err(RustGenError::at(
        name,
        format!("unsupported history element pattern in `StateXOK`: {pat:?}"),
    ))
}
