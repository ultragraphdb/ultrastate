// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits short-circuit `node_eqb'`, `node_eqb'_ok`, and `node_eq_sym'` into `Text.v`.

use super::super::lemmas_emit::helpers::format_z;
use crate::{CoreDomains, FieldDomain};

pub(super) fn emit_short_circuit_node_eqb(out: &mut String, domains: &CoreDomains) {
    let fields = domains.record_fields("Node").unwrap_or(&[]);
    let mut expr = "true".to_owned();
    let mut destructs = Vec::with_capacity(fields.len());
    let mut proofs = Vec::with_capacity(fields.len());
    for (idx, (_, dom)) in fields.iter().enumerate() {
        destructs.push(format!(
            "lazymatch type of H with (if ?c then _ else false) = true => destruct c eqn:H{idx}; [ cbn in H | discriminate ] end."
        ));
        proofs.push(node_field_proof(idx, dom));
    }
    for (fname, dom) in fields.iter().rev() {
        let cond = node_field_eq_bool(fname, dom);
        expr = format!("if {cond} then {expr} else false");
    }
    let sym_hint = if fields.iter().any(|(_, d)| {
        matches!(
            d,
            FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. }
        )
    }) {
        "symmetry; eauto"
    } else {
        "symmetry; exact H"
    };
    let proof_body = if proofs.is_empty() {
        "exact I".to_owned()
    } else {
        format!("conjuncts; [ {} ]", proofs.join("\n    | "))
    };
    out.push_str(&format!(
        "Definition node_eqb' (a b : Node) : bool :=\n  {expr}.\n\n\
         Lemma node_eqb'_ok : forall a b, node_eqb' a b = true -> NodeEq a b.\n\
         Proof.\n  \
           intros a b H. unfold node_eqb' in H. unfold NodeEq.\n  \
           {}\n  \
           {proof_body}.\n\
         Qed.\n\n\
         Lemma node_eq_sym' : forall a b, NodeEq a b -> NodeEq b a.\n\
         Proof.\n  \
           intros a b H. unfold NodeEq in *.\n  \
           repeat match goal with K : _ /\\ _ |- _ => destruct K end.\n  \
           conjuncts; intros; first [ {sym_hint} | match goal with K : _ |- _ => symmetry; exact K end ].\n\
         Qed.\n\n",
        destructs.join("\n  ")
    ));
}

fn node_field_proof(idx: usize, dom: &FieldDomain) -> String {
    let h = format!("H{idx}");
    match dom {
        FieldDomain::IntRange { .. } => format!("exact (proj1 (Z.eqb_eq _ _) {h})"),
        FieldDomain::Bool => format!("exact (eqb_prop _ _ {h})"),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("exact (proj2 ({n}_eqb_ok _ _) {h})"),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            let eqb = elem_eqb_fn(elem);
            let dec = dec_lemma_for(elem);
            format!("exact (proj2 (d_list {eqb} {dec} _ _) {h})")
        }
        FieldDomain::Fun { value, .. } => {
            let to_eq = to_eq_call(
                value,
                &format!(
                    "({h} x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ]))"
                ),
            );
            format!("intros x Hx; rewrite every_in in {h}; cbv beta in {h}; exact {to_eq}")
        }
        FieldDomain::Set { .. } => format!(
            "intros x Hx; rewrite every_in in {h}; cbv beta in {h}; exact (eqb_prop _ _ ({h} x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ])))"
        ),
        FieldDomain::Set2D { .. } => format!(
            "intros x Hx y Hy; rewrite every_in in {h}; cbv beta in {h}; specialize ({h} x ltac:(first [ apply members_in; exact Hx | apply zr_in; unfold Member in *; cbn in *; lia ])); rewrite every_in in {h}; cbv beta in {h}; exact (eqb_prop _ _ ({h} y ltac:(first [ apply members_in; exact Hy | apply zr_in; unfold Member in *; cbn in *; lia ])))"
        ),
    }
}

fn dec_lemma_for(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "d_eq".to_owned(),
        FieldDomain::Bool => "d_eq_bool".to_owned(),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("{n}_eqb_ok"),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("(d_list {} {})", elem_eqb_fn(elem), dec_lemma_for(elem))
        }
        FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => {
            "d_eq".to_owned()
        }
    }
}

fn to_eq_call(dom: &FieldDomain, hyp_expr: &str) -> String {
    match dom {
        FieldDomain::IntRange { .. } => format!("(proj1 (Z.eqb_eq _ _) {hyp_expr})"),
        FieldDomain::Bool => format!("(eqb_prop _ _ {hyp_expr})"),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("(proj2 ({n}_eqb_ok _ _) {hyp_expr})"),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => format!(
            "(proj2 (d_list {} {} _ _) {hyp_expr})",
            elem_eqb_fn(elem),
            dec_lemma_for(elem)
        ),
        FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => {
            format!("(proj1 (Z.eqb_eq _ _) {hyp_expr})")
        }
    }
}

fn node_field_eq_bool(fname: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => format!("({fname} a =? {fname} b)"),
        FieldDomain::Bool => format!("(Bool.eqb ({fname} a) ({fname} b))"),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("({n}_eqb ({fname} a) ({fname} b))"),
        FieldDomain::Fun { lo, hi, value } => format!(
            "(every (fun x => {} ({fname} a x) ({fname} b x)) (zr {} {}))",
            elem_eqb_fn(value),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "(every (fun x => Bool.eqb ({fname} a x) ({fname} b x)) (zr {} {}))",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(every (fun x => every (fun y => Bool.eqb ({fname} a x y) ({fname} b x y)) (zr {} {})) (zr {} {}))",
            format_z(*inner_lo),
            format_z(*inner_hi),
            format_z(*outer_lo),
            format_z(*outer_hi)
        ),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("(list_eqb {} ({fname} a) ({fname} b))", elem_eqb_fn(elem))
        }
    }
}

fn elem_eqb_fn(dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::IntRange { .. } => "Z.eqb".to_owned(),
        FieldDomain::Bool => "Bool.eqb".to_owned(),
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => format!("{n}_eqb"),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            format!("(list_eqb {})", elem_eqb_fn(elem))
        }
        FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => {
            "Z.eqb".to_owned()
        }
    }
}
