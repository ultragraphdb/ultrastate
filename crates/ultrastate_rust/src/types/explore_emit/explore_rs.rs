// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Generates `src/bin/check/explore.rs` (`#![cfg(feature = "explore")]`) implementing
//! `ultrastate_sweep::Model`, optional `ultrastate_sweep::Covering`, `states`, and `read`.

use std::collections::BTreeSet;

use super::explore_model::{
    emit_covering_impl, emit_local_events_fn, emit_model_impl, emit_run_fns, emit_still_fn,
    emit_to_of_fn,
};
use super::expr::{emit_hist_update_fn, strip_outer_parens, ClusterExprCtx, LocalTy};
use super::{
    collect_history_only_records, contains_ident, hist_empty_expr, hist_rust_ty, narrow_int_expr,
    rust_ident, HEADER,
};
use crate::{
    AstTerm, ClusterSchema, CoreDomains, CoreList, CoreShape, PrintedCluster, PrintedDef,
    PrintedSpec, RustGenError, SearchMode,
};

pub(super) fn emit_explore_rs(
    crate_name: &str,
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
) -> Result<String, RustGenError> {
    let n = schema.node_count();
    let is_covering = core_list.cluster().search_mode() == Some(SearchMode::Covering);
    let mut out = String::from(HEADER);
    out.push_str("//! Cluster state exploration via `ultrastate_sweep` (`states` and `read`).\n\n");
    out.push_str("use std::collections::BTreeSet;\nuse std::path::Path;\n");
    if is_covering {
        out.push_str("use ultrastate_sweep::{Covering, CoveringSearch, Model, Property};\n\n");
    } else {
        out.push_str(
            "use std::sync::{Arc, Mutex};\n\
             use ultrastate_sweep::{Model, Property};\n\n",
        );
    }
    out.push_str("use crate::{states_emit, states_read};\n\n");
    emit_history_only_records(&mut out, cluster, domains, schema);
    emit_state_and_action_types(&mut out, crate_name, domains, schema, is_covering);

    let mut body = String::new();
    let ctx = ClusterExprCtx::new(crate_name, spec, cluster, shape, domains, schema);
    for hist in schema.histories() {
        emit_hist_update_fn(&mut body, &ctx, hist, hist.name())?;
    }
    let decided_props = emit_property_fns(&mut body, &ctx, schema)?;
    emit_needed_helpers(&mut body, &ctx)?;
    emit_local_events_fn(&mut body, crate_name, shape, domains)?;
    emit_to_of_fn(&mut body, crate_name, shape, domains)?;
    let single_out = domains.max_out_len() <= 1;
    if is_covering {
        emit_still_fn(&mut body, crate_name, schema, core_list, single_out);
    }
    emit_model_impl(
        &mut body,
        crate_name,
        schema,
        &decided_props,
        single_out,
        is_covering,
    );
    if is_covering {
        emit_covering_impl(&mut body, schema, core_list);
    }
    emit_run_fns(&mut body, is_covering, core_list);

    emit_needed_small_helpers(&mut out, crate_name, n, &body);
    out.push_str(&body);
    Ok(out)
}

fn emit_history_only_records(
    out: &mut String,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) {
    for (rname, _ctor, fields) in collect_history_only_records(cluster, domains, schema) {
        let f_decls: Vec<String> = fields
            .iter()
            .map(|(f, ty)| format!("    pub(crate) {}: {ty},", rust_ident(f)))
            .collect();
        let params: Vec<String> = fields
            .iter()
            .map(|(f, ty)| format!("{}: {ty}", rust_ident(f)))
            .collect();
        let inits: Vec<String> = fields.iter().map(|(f, _)| rust_ident(f)).collect();
        out.push_str(&format!(
            "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\n\
             pub(crate) struct {rname} {{\n{}\n}}\n\n\
             impl {rname} {{\n    \
                 pub(crate) fn try_new({}) -> Option<Self> {{\n        \
                     Some(Self {{ {} }})\n    \
                 }}\n\
             }}\n\n",
            f_decls.join("\n"),
            params.join(", "),
            inits.join(", ")
        ));
    }
}

fn emit_state_and_action_types(
    out: &mut String,
    crate_name: &str,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    is_covering: bool,
) {
    let n = schema.node_count();
    let mut h_fields = Vec::new();
    let mut h_inits = Vec::new();
    for hist in schema.histories() {
        let rn = rust_ident(hist.name());
        h_fields.push(format!("    pub(crate) {rn}: {},", hist_rust_ty(hist)));
        h_inits.push(format!("            {rn}: {},", hist_empty_expr(hist)));
    }
    let init_p = narrow_int_expr(crate_name, "i64::try_from(p).unwrap_or(0)", domains);
    out.push_str(&format!(
        "pub(crate) const NODE_COUNT: usize = {n};\n\n\
         #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\n\
         pub(crate) struct ClusterState {{\n\
             pub(crate) nodes: [{crate_name}::Node; NODE_COUNT],\n\
             pub(crate) net: Vec<{crate_name}::Message>,\n{}\n}}\n\n\
         #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\n\
         pub(crate) struct ClusterAction {{\n\
             pub(crate) proc: usize,\n\
             pub(crate) event: {crate_name}::Event,\n}}\n\n",
        h_fields.join("\n")
    ));
    if is_covering {
        out.push_str(&format!(
            "#[derive(Clone, Debug, PartialEq, Eq, Hash)]\n\
             pub(crate) struct ClusterControl {{\n\
                 pub(crate) nodes: [{crate_name}::Node; NODE_COUNT],\n{}\n}}\n\n",
            h_fields.join("\n")
        ));
    }
    out.push_str(&format!(
        "pub(crate) fn initial_state() -> ClusterState {{\n\
             ClusterState {{\n\
                 nodes: std::array::from_fn(|p| {crate_name}::init_node({init_p})),\n\
                 net: Vec::new(),\n{}\n    }}\n}}\n\n",
        h_inits.join("\n")
    ));
}

fn emit_needed_small_helpers(out: &mut String, crate_name: &str, n: usize, body: &str) {
    let last = n.saturating_sub(1);
    if contains_ident(body, "node_at") {
        out.push_str(&format!(
            "pub(crate) fn node_at(nodes: &[{crate_name}::Node], q: i64) -> {crate_name}::Node {{\n\
                 let idx = usize::try_from(q).unwrap_or(0).min({last});\n\
                 nodes[idx]\n}}\n\n"
        ));
    }
    if contains_ident(body, "hist_idx") {
        out.push_str(
            "pub(crate) fn hist_idx(q: i64, lo: i64) -> usize {\n\
                 q.checked_sub(lo).and_then(|d| usize::try_from(d).ok()).unwrap_or(0)\n}\n\n",
        );
    }
    if contains_ident(body, "concat_set") {
        out.push_str(
            "pub(crate) fn concat_set<T: Copy + Ord>(a: &[T], b: &[T]) -> Vec<T> {\n\
                 let mut out = a.to_vec();\n\
                 for &item in b {\n\
                     if let Err(pos) = out.binary_search(&item) {\n\
                         out.insert(pos, item);\n\
                     }\n\
                 }\n\
                 out\n}\n\n",
        );
    }
    if contains_ident(body, "concat_vec") {
        out.push_str(
            "pub(crate) fn concat_vec<T: Copy>(a: &[T], b: &[T]) -> Vec<T> {\n\
                 let mut out = Vec::with_capacity(a.len() + b.len());\n\
                 out.extend_from_slice(a);\n\
                 out.extend_from_slice(b);\n\
                 out\n}\n\n",
        );
    }
    out.push_str(&format!(
        "pub(crate) fn insert_msg(net: &mut Vec<{crate_name}::Message>, msg: {crate_name}::Message) -> bool {{\n\
             match net.binary_search(&msg) {{\n\
                 Ok(_) => false,\n\
                 Err(pos) => {{ net.insert(pos, msg); true }}\n\
             }}\n}}\n\n"
    ));
}

fn emit_property_fns(
    out: &mut String,
    ctx: &ClusterExprCtx<'_>,
    schema: &ClusterSchema,
) -> Result<Vec<String>, RustGenError> {
    let mut decided = Vec::new();
    for prop in schema.properties() {
        if !prop.has_exec_x() {
            continue;
        }
        let pname = prop.name();
        let Some(body) = prop.exec_x_body() else {
            continue;
        };
        let (_, inner) = peel_fun_all(body);
        let c = ctx.with_local("sx", "sx".to_owned(), LocalTy::State);
        let expr = c.lower(pname, inner)?;
        let fn_name = format!("prop_{}", rust_ident(pname));
        out.push_str(&format!(
            "pub(crate) fn {fn_name}(sx: &ClusterState) -> bool {{\n    {}\n}}\n\n",
            strip_outer_parens(&expr)
        ));
        decided.push(pname.to_owned());
    }
    Ok(decided)
}

fn emit_needed_helpers(out: &mut String, ctx: &ClusterExprCtx<'_>) -> Result<(), RustGenError> {
    let mut emitted = BTreeSet::new();
    loop {
        let pending: Vec<String> = ctx
            .helpers_needed
            .borrow()
            .difference(&emitted)
            .cloned()
            .collect();
        if pending.is_empty() {
            break;
        }
        for key in pending {
            let _i = emitted.insert(key.clone());
            if let Some(short) = key.strip_prefix("SPEC:") {
                let Some(PrintedDef::Definition { body, .. }) = ctx
                    .cluster
                    .spec_defs()
                    .get(short)
                    .or_else(|| ctx.spec.get(short))
                else {
                    continue;
                };
                emit_one_helper(out, ctx, short, "spec", body)?;
            } else {
                let Some(PrintedDef::Definition { body, .. }) = ctx.cluster.exec_defs().get(&key)
                else {
                    continue;
                };
                emit_one_helper(out, ctx, &key, "exec", body)?;
            }
        }
    }
    Ok(())
}

fn emit_one_helper(
    out: &mut String,
    ctx: &ClusterExprCtx<'_>,
    short: &str,
    prefix: &str,
    body: &AstTerm,
) -> Result<(), RustGenError> {
    let (binders, inner) = peel_fun_binders(body);
    let mut c = ctx.clone_empty_locals();
    let mut params = Vec::new();
    for b in binders {
        if matches!(b.ty(), AstTerm::Ident(t) if t == "Proof.Spec.Constants") {
            continue;
        }
        let rn = rust_ident(b.name());
        let (rust_ty, lty) = helper_param_ty(ctx.crate_name, b.ty());
        params.push(format!("{rn}: {rust_ty}"));
        c = c.with_local(b.name(), rn, lty);
    }
    let expr = c.lower(short, inner)?;
    let ret_ty = if short == "NewlyCommitted" {
        "Vec<Commitment>"
    } else if short == "IsImportant" || short.ends_with('X') {
        "bool"
    } else {
        "i64"
    };
    out.push_str(&format!(
        "fn {prefix}_{}({}) -> {ret_ty} {{\n    {}\n}}\n\n",
        rust_ident(short),
        params.join(", "),
        strip_outer_parens(&expr)
    ));
    Ok(())
}

fn helper_param_ty(crate_name: &str, ty: &AstTerm) -> (String, LocalTy) {
    match ty {
        AstTerm::Ident(t) if t == "Proof.Exec.StateX" || t == "Proof.Spec.State" => {
            ("&ClusterState".to_owned(), LocalTy::State)
        }
        AstTerm::Ident(t) if t == "Proof.Spec.Node" => {
            (format!("{crate_name}::Node"), LocalTy::Node)
        }
        AstTerm::App { head, .. } if matches!(head.as_ref(), AstTerm::Ident(h) if h.ends_with("list")) => {
            ("&[Commitment]".to_owned(), LocalTy::Seq)
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::App { .. }
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => ("i64".to_owned(), LocalTy::Int),
    }
}

fn peel_fun_all(term: &AstTerm) -> (Vec<String>, &AstTerm) {
    let mut names = Vec::new();
    let mut cur = term;
    while let AstTerm::Fun { binders, body } = cur {
        names.extend(binders.iter().map(|b| b.name().to_owned()));
        cur = body;
    }
    (names, cur)
}

fn peel_fun_binders(term: &AstTerm) -> (Vec<crate::Binder>, &AstTerm) {
    let mut out = Vec::new();
    let mut cur = term;
    while let AstTerm::Fun { binders, body } = cur {
        out.extend(binders.iter().cloned());
        cur = body;
    }
    (out, cur)
}
