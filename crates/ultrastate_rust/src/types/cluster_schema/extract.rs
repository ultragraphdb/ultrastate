// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Extraction helpers for [`ClusterSchema::analyze`].

use std::collections::BTreeSet;

use super::ast_eval::{
    as_bin_app, eval_member_pred, flatten_and, peel_foralls, peel_fun, prop_has_exists_over_set,
    SPEC_PREFIX,
};
use super::histories::HistoryField;
use super::ClusterProperty;
use crate::{
    AstTerm, CoreDomains, CoreList, PrintedCluster, PrintedDef, PrintedSpec, RustGenError,
    StillMode,
};

pub(super) fn extract_member_info(
    state_x_ok: &AstTerm,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
) -> Result<(Option<String>, usize), RustGenError> {
    let first = flatten_and(state_x_ok)
        .into_iter()
        .next()
        .ok_or_else(|| RustGenError::at("StateXOK", "empty `StateXOK` body"))?;
    let (binders, _) = peel_foralls(first);
    if let Some(pred_term) = binders.get(1).map(crate::Binder::ty) {
        if let AstTerm::App { head, .. } = pred_term {
            if let AstTerm::Ident(h) = head.as_ref() {
                if let Some(short) = h.strip_prefix(SPEC_PREFIX) {
                    if let Some(PrintedDef::Definition { body, .. }) =
                        cluster.spec_defs().get(short).or_else(|| spec.get(short))
                    {
                        if let Some((lo, hi)) = eval_member_pred(body, spec, cluster, domains) {
                            let count = usize::try_from((hi - lo + 1).max(0))
                                .map_err(|_| RustGenError::at("N", "node count overflow"))?;
                            return Ok((Some(short.to_owned()), count));
                        }
                    }
                }
                if h.ends_with(".Member") || h == "Member" {
                    if let Some((lo, hi)) = eval_member_pred(pred_term, spec, cluster, domains) {
                        let count = usize::try_from((hi - lo + 1).max(0))
                            .map_err(|_| RustGenError::at("N", "node count overflow"))?;
                        return Ok((None, count));
                    }
                }
            }
        }
    }
    Err(RustGenError::at(
        "StateXOK",
        format!("could not extract node membership predicate from first conjunct: {first:?}"),
    ))
}

pub(super) fn extract_take_parts(
    cluster: &PrintedCluster,
) -> Result<(String, String, String, String, Vec<AstTerm>), RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = cluster.spec_defs().get("Take") else {
        return Err(RustGenError::at("Take", "missing `Take` in `Spec.v`"));
    };
    let (names, inner) = peel_fun(body);
    let [p, e, st, _st_p] = names
        .iter()
        .rev()
        .take(4)
        .rev()
        .cloned()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| RustGenError::at("Take", "expected `Take p e st st'`"))?;
    let (r_name, conj_body) = match inner {
        AstTerm::Let {
            name,
            body: let_body,
            ..
        } => (name.clone(), let_body.as_ref()),
        other @ (AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::App { .. }
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_)) => ("r".to_owned(), other),
    };
    let conjuncts = flatten_and(conj_body).into_iter().cloned().collect();
    Ok((p, e, st, r_name, conjuncts))
}

pub(super) fn extract_take_x_args(cluster: &PrintedCluster) -> Result<Vec<AstTerm>, RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = cluster.exec_defs().get("takeX") else {
        return Err(RustGenError::at("takeX", "missing `takeX` in `Exec.v`"));
    };
    let (_, mut cur) = peel_fun(body);
    while let AstTerm::Let { body: inner, .. } = cur {
        cur = inner;
    }
    if let AstTerm::Match { branches, .. } = cur {
        if let Some(then_b) = branches.first() {
            if let Some((AstTerm::App { args, .. }, _)) =
                as_bin_app(then_b.body(), "Corelib.Init.Datatypes.cons")
            {
                return Ok(args.iter().map(|a| a.term().clone()).collect());
            }
        }
    }
    Err(RustGenError::at(
        "takeX",
        "unexpected `takeX` structure (expected `if ... then [mkStateX ...] else []`)",
    ))
}

pub(super) fn extract_init_x_args(cluster: &PrintedCluster) -> Result<Vec<AstTerm>, RustGenError> {
    let Some(PrintedDef::Definition { body, .. }) = cluster.exec_defs().get("initX") else {
        return Err(RustGenError::at("initX", "missing `initX` in `Exec.v`"));
    };
    let (_, inner) = peel_fun(body);
    if let AstTerm::App { args, .. } = inner {
        return Ok(args.iter().map(|a| a.term().clone()).collect());
    }
    Err(RustGenError::at(
        "initX",
        "expected `mkStateX ...` in `initX`",
    ))
}

pub(super) fn validate_set_directives(
    core_list: &CoreList,
    histories: &[HistoryField],
) -> Result<(), RustGenError> {
    for sv in core_list.cluster().set_vars() {
        let Some(hist) = histories.iter().find(|h| h.name() == sv) else {
            return Err(RustGenError::at(
                "core.txt",
                format!("`set {sv}` does not match any history field on `State`"),
            ));
        };
        if !hist.is_set() {
            return Err(RustGenError::at(
                "core.txt",
                format!("`set {sv}` names a sequence history field"),
            ));
        }
    }
    Ok(())
}

pub(super) fn resolve_still_x(
    cluster: &PrintedCluster,
    core_list: &CoreList,
) -> Result<Option<AstTerm>, RustGenError> {
    if core_list.cluster().still_mode() == Some(&StillMode::Computed) {
        if !cluster.has_still_x() {
            return Err(RustGenError::at(
                "stillX",
                "`still computed` requires `stillX` and `stillX_ok` in `Exec.v`",
            ));
        }
        let Some(PrintedDef::Definition { body, .. }) = cluster.exec_defs().get("stillX") else {
            return Err(RustGenError::at("stillX", "missing `stillX` definition"));
        };
        return Ok(Some(body.clone()));
    }
    Ok(None)
}

pub(super) fn build_properties(
    cluster: &PrintedCluster,
    set_hist_names: &BTreeSet<String>,
) -> Vec<ClusterProperty> {
    let mut out = Vec::with_capacity(cluster.properties_order().len());
    for name in cluster.properties_order() {
        let has_exec_x = cluster.decided_properties().iter().any(|p| p == name);
        let has_explored = cluster.explored_properties().contains(name);
        let exec_x_body = cluster.exec_defs().get(&format!("{name}X")).and_then(|d| {
            if let PrintedDef::Definition { body, .. } = d {
                Some(body.clone())
            } else {
                None
            }
        });
        let has_exists_over_set_history = prop_has_exists_over_set(
            cluster.spec_defs(),
            name,
            set_hist_names,
            &mut BTreeSet::new(),
        );
        out.push(ClusterProperty {
            name: name.clone(),
            has_exec_x,
            has_explored,
            has_exists_over_set_history,
            exec_x_body,
        });
    }
    out
}
