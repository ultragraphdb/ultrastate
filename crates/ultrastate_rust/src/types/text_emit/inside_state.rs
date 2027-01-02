// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits history-only record `inside_<R>'`, `inside'`, and `inside_ok` into `Text.v`.

use std::collections::BTreeSet;

use super::super::lemmas_emit::helpers::format_z;
use super::inside::join_andb_right;
use super::types_read::read_history_expr;
use crate::{
    AstTerm, ClusterSchema, CoreDomains, HistoryElem, HistoryField, HistoryKind, PrintedCluster,
    PrintedSpec,
};

pub(super) fn emit_history_only_record_inside(
    out: &mut String,
    _spec: &PrintedSpec,
    _cluster: &PrintedCluster,
    domains: &CoreDomains,
    rec_name: &str,
    ok_body: &AstTerm,
) {
    let inner = match ok_body {
        AstTerm::Fun { body, .. } => body.as_ref(),
        other @ (AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::App { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_)) => other,
    };
    let expr = render_prop_bool(inner, domains);
    out.push_str(&format!(
        "Definition inside_{rec_name}' (a : {rec_name}) : bool := {expr}.\n\
         Lemma inside_{rec_name}_ok : forall a, decides ({rec_name}OK a) (inside_{rec_name}' a).\n\
         Proof. intros a. unfold {rec_name}OK, inside_{rec_name}'. written_by fail. Qed.\n\n"
    ));
}

fn render_prop_bool(term: &AstTerm, domains: &CoreDomains) -> String {
    match term {
        AstTerm::App { head, args, .. } => {
            if let AstTerm::Ident(h) = head.as_ref() {
                if h == "Corelib.Init.Logic.and" && args.len() >= 2 {
                    let l = render_prop_bool(args[args.len() - 2].term(), domains);
                    let r = render_prop_bool(args[args.len() - 1].term(), domains);
                    return format!("({l} && {r})");
                }
                if h == "Corelib.Init.Logic.or" && args.len() >= 2 {
                    let l = render_prop_bool(args[args.len() - 2].term(), domains);
                    let r = render_prop_bool(args[args.len() - 1].term(), domains);
                    return format!("({l} || {r})");
                }
                if (h.ends_with(".Z.le") || h == "Z.le") && args.len() >= 2 {
                    let l = render_val_expr(args[args.len() - 2].term(), domains);
                    let r = render_val_expr(args[args.len() - 1].term(), domains);
                    return format!("({l} <=? {r})");
                }
                if (h.ends_with(".Z.lt") || h == "Z.lt") && args.len() >= 2 {
                    let l = render_val_expr(args[args.len() - 2].term(), domains);
                    let r = render_val_expr(args[args.len() - 1].term(), domains);
                    return format!("({l} <? {r})");
                }
                if h == "Corelib.Init.Logic.eq" && args.len() >= 2 {
                    let l = render_val_expr(args[args.len() - 2].term(), domains);
                    let r = render_val_expr(args[args.len() - 1].term(), domains);
                    return format!("({l} =? {r})");
                }
            }
            "true".to_owned()
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => "true".to_owned(),
    }
}

fn render_val_expr(term: &AstTerm, domains: &CoreDomains) -> String {
    match term {
        AstTerm::Int(n) => format_z(*n),
        AstTerm::Ident(id) => id.strip_prefix("Proof.Spec.").unwrap_or(id).to_owned(),
        AstTerm::App { head, args, .. } => {
            if let AstTerm::Ident(h) = head.as_ref() {
                if let Some(short) = h.strip_prefix("Proof.Spec.") {
                    if domains.const_ints().contains_key(short)
                        || domains.const_bools().contains_key(short)
                    {
                        return short.to_owned();
                    }
                    if let Some(last) = args.last() {
                        if matches!(last.term(), AstTerm::Ident(v) if v == "C") {
                            return short.to_owned();
                        }
                        return format!("({short} {})", render_val_expr(last.term(), domains));
                    }
                    return short.to_owned();
                }
            }
            "0".to_owned()
        }
        AstTerm::BigInt(s) => s.clone(),
        AstTerm::Bool(b) => {
            if *b {
                "true".to_owned()
            } else {
                "false".to_owned()
            }
        }
        AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => "0".to_owned(),
    }
}

pub(super) fn emit_state_inside(
    out: &mut String,
    schema: &ClusterSchema,
    emitted_recs: &BTreeSet<String>,
) {
    let mut parts = vec![
        "(forallb (fun q => inside_Node' (look n0 0 (n0 :: ns) q)) (members N))".to_owned(),
        "(forallb inside_Message' ms)".to_owned(),
    ];
    for (i, hist) in schema.histories().iter().enumerate() {
        parts.push(history_inside_expr(hist, &format!("h{i}")));
    }
    let mut ok_tacs = vec![
        "apply inside_Node_ok".to_owned(),
        "apply inside_Message_ok".to_owned(),
    ];
    for r in emitted_recs {
        ok_tacs.push(format!("apply inside_{r}_ok"));
    }
    let hv_binds: String = (0..schema.histories().len())
        .map(|i| format!(" h{i}"))
        .collect();
    out.push_str(&format!(
        "Definition inside' (w : State') : bool :=\n  \
           match w with\n  \
           | state' n0 ns ms{hv_binds} => {}\n  \
           end.\n\n\
         Theorem inside_ok : forall w, decides (StateXOK (read' w)) (inside' w).\n\
         Proof.\n  \
           intros w. destruct w. unfold StateXOK, read', inside'. cbn.\n  \
           unfold members. written_by ltac:(first [ {} ]).\n\
         Qed.\n\n",
        join_andb_right(&parts),
        ok_tacs.join(" | ")
    ));
}

fn history_inside_expr(hist: &HistoryField, var: &str) -> String {
    let read_e = read_history_expr(hist, var);
    let idx_vars: Vec<String> = (0..hist.indices().len()).map(|i| format!("q{i}")).collect();
    let list_expr = if idx_vars.is_empty() {
        read_e
    } else {
        let mut inner = var.to_owned();
        for (idx, q) in hist.indices().iter().zip(&idx_vars) {
            inner = format!("(look [] {} {inner} {q})", format_z(idx.lo()));
        }
        inner
    };
    let elem_check = history_elem_inside_list(hist.elem(), &list_expr);
    let mut body = match hist.kind() {
        HistoryKind::Set { .. } => elem_check,
        HistoryKind::Seq { max_len, .. } => {
            format!("((len {list_expr} <=? {max_len}) && {elem_check})")
        }
    };
    for (idx, q) in hist.indices().iter().zip(&idx_vars).rev() {
        body = format!(
            "(forallb (fun {q} => {body}) (zr {} {}))",
            format_z(idx.lo()),
            format_z(idx.hi())
        );
    }
    body
}

fn history_elem_inside_list(elem: &HistoryElem, list_expr: &str) -> String {
    match elem {
        HistoryElem::Pair(a, b) => format!(
            "(all2 (fun a b => {} && {}) {list_expr})",
            hist_leaf_bool("a", a),
            hist_leaf_bool("b", b)
        ),
        HistoryElem::Triple(a, b, c) => format!(
            "(all3 (fun a b c => {} && ({} && {})) {list_expr})",
            hist_leaf_bool("a", a),
            hist_leaf_bool("b", b),
            hist_leaf_bool("c", c)
        ),
        HistoryElem::IntRange { .. }
        | HistoryElem::Bool
        | HistoryElem::Enum(_)
        | HistoryElem::Record(_) => {
            format!(
                "(forallb (fun x => {}) {list_expr})",
                hist_leaf_bool("x", elem)
            )
        }
    }
}

fn hist_leaf_bool(var: &str, elem: &HistoryElem) -> String {
    match elem {
        HistoryElem::IntRange { lo, hi, .. } => {
            format!(
                "(({} <=? {var}) && ({var} <=? {}))",
                format_z(*lo),
                format_z(*hi)
            )
        }
        HistoryElem::Bool | HistoryElem::Enum(_) => "true".to_owned(),
        HistoryElem::Record(r) => format!("(inside_{r}' {var})"),
        HistoryElem::Pair(a, b) => format!(
            "({} && {})",
            hist_leaf_bool(&format!("(fst {var})"), a),
            hist_leaf_bool(&format!("(snd {var})"), b)
        ),
        HistoryElem::Triple(a, b, c) => format!(
            "({} && ({} && {}))",
            hist_leaf_bool(&format!("(fst (fst {var}))"), a),
            hist_leaf_bool(&format!("(snd (fst {var}))"), b),
            hist_leaf_bool(&format!("(snd {var})"), c)
        ),
    }
}
