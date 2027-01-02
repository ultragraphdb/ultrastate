// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `state_same'`, `state_rel'`, `truths'`, `Cases'`, `compare'`, `agree_means`, and
//! `agree_inside` into `Text.v`.

use super::super::lemmas_emit::helpers::format_z;
use super::compare_node::emit_short_circuit_node_eqb;
use crate::{
    ClusterSchema, CoreDomains, CoreList, HistoryElem, HistoryField, PrintedCluster, StillMode,
};

pub(super) fn emit_compare_section(
    out: &mut String,
    cluster: &PrintedCluster,
    domains: &CoreDomains,
    schema: &ClusterSchema,
    core_list: &CoreList,
) {
    emit_short_circuit_node_eqb(out, domains);
    emit_state_same_and_rel(out, cluster, schema);
    emit_truths_and_compare(out, schema, core_list);
}

fn join_andb_right(parts: &[String]) -> String {
    let Some((last, rest)) = parts.split_last() else {
        return "true".to_owned();
    };
    let mut acc = last.clone();
    for p in rest.iter().rev() {
        acc = format!("({p} && {acc})");
    }
    acc
}

fn emit_state_same_and_rel(out: &mut String, cluster: &PrintedCluster, schema: &ClusterSchema) {
    let nodes_x = schema.nodes_x_field();
    let net_x = schema.net_x_field();
    let mut bool_parts = vec![
        format!("(every (fun q => node_eqb' ({nodes_x} a q) ({nodes_x} b q)) (members N))"),
        format!("(alike Message_eqb ({net_x} a) ({net_x} b))"),
    ];
    let mut rel_parts = vec![
        format!("(forall q, Member N q -> NodeEq ({nodes_x} a q) ({nodes_x} b q))"),
        format!("(forall m, In m ({net_x} a) <-> In m ({net_x} b))"),
    ];
    let mut hyp_names = vec!["Hn".to_owned(), "Hm".to_owned()];
    let mut proofs = vec![
        "intros q Hq; rewrite every_in in Hn; cbv beta in Hn; exact (node_eqb'_ok _ _ (Hn q (proj2 (members_in N q) Hq)))".to_owned(),
        "exact (alike_same Message_eqb (fun x y => proj2 (Message_eqb_ok x y)) _ _ Hm)".to_owned(),
    ];
    for (k, hist) in schema.histories().iter().enumerate() {
        let hk = format!("Hh{k}");
        let (b_part, r_part, p_part) = history_same_and_rel(hist, cluster, &hk);
        bool_parts.push(b_part);
        rel_parts.push(r_part);
        hyp_names.push(hk);
        proofs.push(p_part);
    }
    let mut splits = Vec::new();
    for i in 0..hyp_names.len() - 1 {
        let left = &hyp_names[i];
        let right = if i + 2 == hyp_names.len() {
            &hyp_names[i + 1]
        } else {
            "H"
        };
        splits.push(format!(
            "apply andb_true_iff in H; destruct H as [{left} {right}]."
        ));
    }
    out.push_str(&format!(
        "Definition state_same' (a b : StateX) : bool :=\n  {}.\n\n\
         Definition state_rel' (a b : StateX) : Prop :=\n  {}.\n\n\
         Lemma state_same'_ok : forall a b, state_same' a b = true -> state_rel' a b.\n\
         Proof.\n  \
           intros a b H. unfold state_same' in H. unfold state_rel'.\n  \
           {}\n  \
           conjuncts; [ {} ].\n\
         Qed.\n\n\
         Lemma state_rel'_sym : forall a b, state_rel' a b -> state_rel' b a.\n\
         Proof.\n  \
           intros a b H. unfold state_rel' in *.\n  \
           repeat match goal with K : _ /\\ _ |- _ => destruct K end.\n  \
           conjuncts; intros;\n    \
             first [ apply node_eq_sym'; eauto\n          \
                   | apply iff_sym; eauto\n          \
                   | symmetry; eauto ].\n\
         Qed.\n\n",
        join_andb_right(&bool_parts),
        rel_parts.join(" /\\\n  "),
        splits.join(" "),
        proofs.join("\n    | ")
    ));
}

fn history_elem_dec<F: Fn(&str) -> bool>(elem: &HistoryElem, spec_has_rec_eqb: &F) -> String {
    match elem {
        HistoryElem::IntRange { .. } => "d_eq".to_owned(),
        HistoryElem::Bool => "d_eq_bool".to_owned(),
        HistoryElem::Enum(n) | HistoryElem::Record(n) => {
            if spec_has_rec_eqb(n) {
                format!("{n}_eqb_ok")
            } else {
                format!("core_{n}_eqb_ok")
            }
        }
        HistoryElem::Pair(a, b) => format!(
            "(d_pair {} {} {} {})",
            a.gallina_eqb(spec_has_rec_eqb),
            b.gallina_eqb(spec_has_rec_eqb),
            history_elem_dec(a, spec_has_rec_eqb),
            history_elem_dec(b, spec_has_rec_eqb)
        ),
        HistoryElem::Triple(a, b, c) => {
            let ab_eq = format!(
                "(pair_eqb {} {})",
                a.gallina_eqb(spec_has_rec_eqb),
                b.gallina_eqb(spec_has_rec_eqb)
            );
            let ab_dec = format!(
                "(d_pair {} {} {} {})",
                a.gallina_eqb(spec_has_rec_eqb),
                b.gallina_eqb(spec_has_rec_eqb),
                history_elem_dec(a, spec_has_rec_eqb),
                history_elem_dec(b, spec_has_rec_eqb)
            );
            format!(
                "(d_pair {ab_eq} {} {ab_dec} {})",
                c.gallina_eqb(spec_has_rec_eqb),
                history_elem_dec(c, spec_has_rec_eqb)
            )
        }
    }
}

fn history_same_and_rel(
    hist: &HistoryField,
    cluster: &PrintedCluster,
    hk: &str,
) -> (String, String, String) {
    let hx = hist.x_name();
    let idx_vars: Vec<String> = (0..hist.indices().len()).map(|i| format!("q{i}")).collect();
    let args = if idx_vars.is_empty() {
        String::new()
    } else {
        format!(" {}", idx_vars.join(" "))
    };
    let has_rec = |n: &str| {
        cluster.spec_defs().get(&format!("{n}_eqb")).is_some()
            || cluster.exec_eqb_ok_types().contains(n)
    };
    let eqb = hist.elem().gallina_eqb(&has_rec);
    let dec = history_elem_dec(hist.elem(), &has_rec);
    let (mut b_expr, mut r_expr) = if hist.is_set() {
        (
            format!("(alike {eqb} ({hx} a{args}) ({hx} b{args}))"),
            format!("(forall y, In y ({hx} a{args}) <-> In y ({hx} b{args}))"),
        )
    } else {
        (
            format!("(list_eqb {eqb} ({hx} a{args}) ({hx} b{args}))"),
            format!("({hx} a{args} = {hx} b{args})"),
        )
    };
    let mut proof = String::new();
    for q in &idx_vars {
        proof.push_str(&format!(
            "intros {q} H{q}; rewrite every_in in {hk}; cbv beta in {hk}; unfold Member in H{q}; cbn in H{q}; specialize ({hk} {q} (proj2 (zr_in _ _ _) H{q})); "
        ));
    }
    if hist.is_set() {
        proof.push_str(&format!(
            "exact (alike_same {eqb} (fun x y => proj2 ({dec} x y)) _ _ {hk})"
        ));
    } else {
        proof.push_str(&format!("exact (proj2 (d_list {eqb} {dec} _ _) {hk})"));
    }
    for (idx, q) in hist.indices().iter().zip(&idx_vars).rev() {
        b_expr = format!(
            "(every (fun {q} => {b_expr}) (zr {} {}))",
            format_z(idx.lo()),
            format_z(idx.hi())
        );
        r_expr = format!(
            "(forall {q}, {} <= {q} <= {} -> {r_expr})",
            format_z(idx.lo()),
            format_z(idx.hi())
        );
    }
    (b_expr, r_expr, proof)
}

fn emit_truths_and_compare(out: &mut String, schema: &ClusterSchema, core_list: &CoreList) {
    let decided: Vec<&str> = schema
        .properties()
        .iter()
        .filter(|p| p.has_exec_x())
        .map(|p| p.name())
        .collect();
    let mut truths_expr = "Told".to_owned();
    for pname in decided.iter().rev() {
        truths_expr = format!("(Truth ({pname}X x) {truths_expr})");
    }
    let still_fn = if core_list.cluster().still_mode() == Some(&StillMode::Computed) {
        "stillX"
    } else {
        "(fun _ => true)"
    };
    out.push_str(&format!(
        "Definition truths' (x : StateX) : Truths := {truths_expr}.\n\
         Definition Cases' := @Compare.Cases State' Changes'.\n\
         Definition compare' : list Cases' -> Verdict :=\n  \
           Compare.compare read' inside' state_same' nextX after' {still_fn} truths'.\n\n\
         Theorem agree_means : forall ls n s, compare' ls = Agree n s ->\n  \
           n = Z.of_nat (length (flat_map listed ls)) /\\\n  \
           s = steps read' nextX (flat_map listed ls) /\\\n  \
           Forall (Agrees read' inside' nextX after' {still_fn} truths' state_rel') (flat_map listed ls).\n\
         Proof.\n  \
           intros ls n s H.\n  \
           exact (Compare.compare_agree read' inside' state_same' nextX after' {still_fn} truths'\n    \
             state_rel' state_same'_ok state_rel'_sym ls n s H).\n\
         Qed.\n\n\
         Theorem agree_inside : forall ls n s, compare' ls = Agree n s ->\n  \
           Forall (fun c => let '(w, _, _) := c in StateXOK (read' w)) (flat_map listed ls).\n\
         Proof.\n  \
           intros ls n s H.\n  \
           destruct (agree_means ls n s H) as [_ [_ HF]].\n  \
           eapply Forall_impl; [|exact HF].\n  \
           intros [[w d] t] HA. destruct HA as [Hi _]. exact (proj2 (inside_ok w) Hi).\n\
         Qed.\n"
    ));
}
