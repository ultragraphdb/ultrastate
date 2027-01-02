// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Cover_<Arm>.v` tying `Cases_<Arm>.cases_<Arm>` to `keys_<Arm>` via `UltraStep.Cover`.

use std::collections::BTreeSet;

use super::cover_keys::{key_expr_from_arg, key_expr_from_node, key_part_prop};
use super::helpers::{
    arrival_message_for, format_instance_expr, format_z, key_part_rocq_type, rocq_raw_type,
    tuple_expr, HEADER,
};
use crate::{ArmCasePlan, CoreDomains, CoreShape, FieldDomain, PrintedSpec, RustGenError};

struct CoverInputs {
    key_binders: Vec<String>,
    key_hyps: Vec<String>,
    key_parts: Vec<String>,
    ev_binders: Vec<String>,
    ev_names: Vec<String>,
    node_key_props: Vec<String>,
    match_eqs: Vec<String>,
    diff_neqs: Vec<String>,
}

fn collect_cover_inputs(
    arm: &str,
    domains: &CoreDomains,
    node_fields: &[(String, FieldDomain)],
    ev_args: &[(String, FieldDomain)],
    reads: &BTreeSet<String>,
) -> CoverInputs {
    let mut inp = CoverInputs {
        key_binders: Vec::new(),
        key_hyps: Vec::new(),
        key_parts: Vec::new(),
        ev_binders: Vec::new(),
        ev_names: Vec::new(),
        node_key_props: Vec::new(),
        match_eqs: Vec::new(),
        diff_neqs: Vec::new(),
    };
    for (fname, fdom) in node_fields {
        if !reads.contains(fname) {
            if fdom.has_at_least_two_values(domains) {
                inp.diff_neqs.push(direct_diff_prop(fname, fdom));
            }
            continue;
        }
        let kv = format!("k_{fname}");
        inp.key_binders
            .push(format!("({kv} : {})", key_part_rocq_type(fdom)));
        inp.key_hyps.push(key_part_prop(&kv, fdom));
        inp.key_parts.push(kv);
        inp.node_key_props
            .push(key_expr_from_node(fname, fdom, "s"));
    }
    for (aname, adom) in ev_args {
        let kv = format!("ke_{aname}");
        let en = format!("a_{aname}");
        inp.key_binders
            .push(format!("({kv} : {})", key_part_rocq_type(adom)));
        inp.key_hyps.push(key_part_prop(&kv, adom));
        inp.key_parts.push(kv);
        inp.ev_binders
            .push(format!("({en} : {})", rocq_raw_type(adom)));
        inp.ev_names.push(en.clone());
        inp.node_key_props.push(key_expr_from_arg(&en, adom));
    }
    let ev_term = if inp.ev_names.is_empty() {
        arm.to_owned()
    } else {
        format!("({arm} {})", inp.ev_names.join(" "))
    };
    inp.match_eqs.push(format!("snd c = {ev_term}"));
    for (fname, fdom) in node_fields {
        if reads.contains(fname) {
            inp.match_eqs.push(direct_eq_prop(fname, fdom, "c"));
        }
    }
    inp
}

fn direct_eq_prop(fname: &str, dom: &FieldDomain, case_var: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(forall x, {} <= x <= {} -> {fname} (fst {case_var}) x = {fname} s x)",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {} <= x <= {} -> forall y, {} <= y <= {} -> {fname} (fst {case_var}) x y = {fname} s x y)",
            format_z(*outer_lo),
            format_z(*outer_hi),
            format_z(*inner_lo),
            format_z(*inner_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => format!("{fname} (fst {case_var}) = {fname} s"),
    }
}

fn direct_diff_prop(fname: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(forall x, {} <= x <= {} -> {fname} (fst c) x <> {fname} (fst c') x)",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {} <= x <= {} -> forall y, {} <= y <= {} -> {fname} (fst c) x y <> {fname} (fst c') x y)",
            format_z(*outer_lo),
            format_z(*outer_hi),
            format_z(*inner_lo),
            format_z(*inner_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => format!("{fname} (fst c) <> {fname} (fst c')"),
    }
}

fn ev_hyp_for(shape: &CoreShape, arm: &str, ev_names: &[String]) -> String {
    if let Some(msg_ctor) = arrival_message_for(shape, arm) {
        let m = if ev_names.is_empty() {
            msg_ctor.to_owned()
        } else {
            format!("({msg_ctor} {})", ev_names.join(" "))
        };
        format!("MessageOK {m}")
    } else {
        let e = if ev_names.is_empty() {
            arm.to_owned()
        } else {
            format!("({arm} {})", ev_names.join(" "))
        };
        let pred = if shape.is_cluster() {
            "LocalEventOK"
        } else {
            "EventOK"
        };
        format!("{pred} {e}")
    }
}

fn cover_set_tactic(
    arm: &str,
    is_cover2: bool,
    cases_list: &str,
    node_k_tuple: &str,
    ev_args: &[(String, FieldDomain)],
    multi_variant: bool,
) -> String {
    let wildcard = if multi_variant { " | _ => False" } else { "" };
    let mut mvars = Vec::with_capacity(ev_args.len());
    let mut sprops = Vec::new();
    for (i, (_, dom)) in ev_args.iter().enumerate() {
        if let FieldDomain::Set { lo, hi } = dom {
            let mv = format!("__ev_{i}");
            let los = format_z(*lo);
            let his = format_z(*hi);
            sprops.push(format!("SubsetOf (zr {los} {his}) {mv}"));
            mvars.push(mv);
        } else {
            mvars.push("_".to_owned());
        }
    }
    let pat = format!("{arm} {}", mvars.join(" "));
    let prop = sprops.join(" /\\ ");
    let ext = "match goal with | H1 : SubsetOf (zr ?lo ?hi) ?f, H2 : SubsetOf (zr ?lo ?hi) ?g |- ?f = ?g => apply (subset_of_ext (zr lo hi) f g (zr_nodup lo hi) H1 H2); let __x := fresh in let __Hx := fresh in intros __x __Hx; cover_at __x __Hx; cover_leaf end";
    let extract_c = format!(
        "assert (Hce : match snd c with {pat} => {prop}{wildcard} end) by (apply in_map_iff in Hc; destruct Hc as [__e [<- __He]]; exact (proj1 (Forall_forall _ _) Cases_{arm}.events_ok_{arm} __e __He))."
    );
    if is_cover2 {
        let extract_c2 = format!(
            "assert (Hce' : match snd c' with {pat} => {prop}{wildcard} end) by (apply in_map_iff in Hc'; destruct Hc' as [__e' [<- __He']]; exact (proj1 (Forall_forall _ _) Cases_{arm}.events_ok_{arm} __e' __He'))."
        );
        format!(
            "pose proof (cover2_in _ _ matches_{arm} differ_{arm} keys_{arm} {cases_list} cover_ok_{arm} {node_k_tuple} Hk) as Hfound.\n  \
             destruct Hfound as [c [c' [Hc [Hc' [M [M' D]]]]]]; exists c, c'; unfold matches_{arm} in M, M'; unfold differ_{arm} in D;\n  \
             {extract_c} {extract_c2}\n  \
             cover_event c M; cover_event c' M'; simpl in Hce, Hce';\n  \
             repeat match goal with H : _ /\\ _ |- _ => destruct H end;\n  \
             cover_facts; repeat match goal with |- _ /\\ _ => split end; first [ exact Hc | exact Hc' | reflexivity | assumption | f_equal; first [ reflexivity | assumption | {ext} ] | cover_leaf ]."
        )
    } else {
        format!(
            "pose proof (cover1_in _ _ matches_{arm} keys_{arm} {cases_list} cover_ok_{arm} {node_k_tuple} Hk) as Hfound.\n  \
             destruct Hfound as [c [Hc M]]; exists c; unfold matches_{arm} in M;\n  \
             {extract_c}\n  \
             cover_event c M; simpl in Hce;\n  \
             repeat match goal with H : _ /\\ _ |- _ => destruct H end;\n  \
             cover_facts; repeat match goal with |- _ /\\ _ => split end; first [ exact Hc | reflexivity | assumption | f_equal; first [ reflexivity | assumption | {ext} ] | cover_leaf ]."
        )
    }
}

fn cover_clauses(
    plan: &ArmCasePlan,
    inp: &CoverInputs,
    cases_list: &str,
    node_k_tuple: &str,
    ev_args: &[(String, FieldDomain)],
    multi_variant: bool,
) -> (String, String, String) {
    let arm = plan.arm();
    let has_sets = ev_args
        .iter()
        .any(|(_, d)| matches!(d, FieldDomain::Set { .. }));
    let m_c = inp.match_eqs.join(" /\\ ");
    if plan.is_cover2() {
        let m_c2 = inp
            .match_eqs
            .iter()
            .map(|e| e.replace("(fst c)", "(fst c')").replace("snd c", "snd c'"))
            .collect::<Vec<_>>()
            .join(" /\\ ");
        let diff_part = if inp.diff_neqs.is_empty() {
            "True".to_owned()
        } else {
            inp.diff_neqs.join(" /\\ ")
        };
        let tactic = if has_sets {
            cover_set_tactic(arm, true, cases_list, node_k_tuple, ev_args, multi_variant)
        } else {
            format!(
                "pose proof (cover2_in _ _ matches_{arm} differ_{arm} keys_{arm} {cases_list} cover_ok_{arm} {node_k_tuple} Hk) as Hfound.\n  \
                 cover2_script Hfound matches_{arm} differ_{arm}."
            )
        };
        (
            format!("cover2 _ _ matches_{arm} differ_{arm} keys_{arm} {cases_list}"),
            format!(
                "exists c c', In c {cases_list} /\\ In c' {cases_list} /\\\n    \
                 {m_c} /\\ {m_c2} /\\\n    {diff_part}"
            ),
            tactic,
        )
    } else {
        let tactic = if has_sets {
            cover_set_tactic(arm, false, cases_list, node_k_tuple, ev_args, multi_variant)
        } else {
            format!(
                "pose proof (cover1_in _ _ matches_{arm} keys_{arm} {cases_list} cover_ok_{arm} {node_k_tuple} Hk) as Hfound.\n  \
                 cover1_script Hfound matches_{arm}."
            )
        };
        (
            format!("cover1 _ _ matches_{arm} keys_{arm} {cases_list}"),
            format!("exists c, In c {cases_list} /\\ {m_c}"),
            tactic,
        )
    }
}

pub(super) fn emit_cover_v(
    _spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    plan: &ArmCasePlan,
    reads: &BTreeSet<String>,
) -> Result<String, RustGenError> {
    let arm = plan.arm();
    let instance = format_instance_expr(shape, domains)?;
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let ev_args = domains.event_args(arm).unwrap_or(&[]);
    let inp = collect_cover_inputs(arm, domains, node_fields, ev_args, reads);
    let ev_hyp = ev_hyp_for(shape, arm, &inp.ev_names);
    let multi_variant = shape.event().variants().len() > 1;
    Ok(render_cover_v(
        plan,
        &instance,
        &inp,
        &ev_hyp,
        ev_args,
        multi_variant,
    ))
}

fn render_cover_v(
    plan: &ArmCasePlan,
    instance: &str,
    inp: &CoverInputs,
    ev_hyp: &str,
    ev_args: &[(String, FieldDomain)],
    multi_variant: bool,
) -> String {
    let arm = plan.arm();
    let k_in_bind = if inp.key_binders.is_empty() {
        String::new()
    } else {
        format!("forall {}, ", inp.key_binders.join(" "))
    };
    let k_in_hyp = if inp.key_hyps.is_empty() {
        String::new()
    } else {
        format!("{} -> ", inp.key_hyps.join(" -> "))
    };
    let k_tuple = tuple_expr(&inp.key_parts);
    let node_k_tuple = tuple_expr(&inp.node_key_props);
    let cases_list = format!("(map fst Cases_{arm}.cases_{arm})");
    let (cover_fn, cover_goal, cover_tactic) = cover_clauses(
        plan,
        inp,
        &cases_list,
        &node_k_tuple,
        ev_args,
        multi_variant,
    );
    let cov_binders = if inp.ev_binders.is_empty() {
        "(s : Node)".to_owned()
    } else {
        format!("(s : Node) {}", inp.ev_binders.join(" "))
    };
    let key_in_app = if inp.node_key_props.is_empty() {
        format!("key_in_{arm}")
    } else {
        format!("(key_in_{arm} {})", inp.node_key_props.join(" "))
    };
    let has_sets = ev_args
        .iter()
        .any(|(_, d)| matches!(d, FieldDomain::Set { .. }));
    let norm_members = if has_sets {
        "  unfold members in *;\n  repeat match goal with H : context [zr ?a (?b - 1)] |- _ => let v := eval compute in (b - 1) in change (b - 1) with v in H end;\n"
    } else {
        ""
    };
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step Cover.\n\
         From Proof Require Import Spec Names Cases_{arm}.\n\
         Import ListNotations.\n\
         Open Scope Z_scope.\n\n\
         Local Instance _inst : Constants := {instance}.\n\n\
         Lemma key_in_{arm} : {k_in_bind}{k_in_hyp}In {k_tuple} keys_{arm}.\n\
         Proof.\n  intros. unfold keys_{arm}. unfold_domains. first [ key_script | in_keys; first [ key_value | cbn [In]; rewrite ?zr_in; lia ] ].\nQed.\n\n\
         Lemma cover_ok_{arm} : {cover_fn} = true.\n\
         Proof. vm_compute. reflexivity. Qed.\n\n\
         Lemma Cover_{arm} : forall {cov_binders},\n\
           NodeOK s -> {ev_hyp} ->\n\
           {cover_goal}.\n\
         Proof.\n\
           intros. unfold_domains. unfold Member in *. repeat match goal with H : _ |- _ => progress cbn in H end. repeat norm_flat.\n\
         {norm_members}\
           assert (Hk : In {node_k_tuple} keys_{arm}) by (apply {key_in_app}; repeat split; rewrite ?length_map; try match goal with | _Hx : In _ (map _ (zr _ _)) |- _ => let _y := fresh \"_y\" in let _Hy := fresh \"_Hy\" in apply in_map_iff in _Hx; destruct _Hx as [_y [<- _Hy]]; apply zr_in in _Hy; repeat match goal with H : forall _z, _ |- _ => first [ add_once (H _y ltac:(lia)) | add_once (H _y ltac:(assumption)) ] end end; first [ reflexivity | dom_tac | intuition lia ]).\n\
           {cover_tactic}\n\
         Qed.\n\n\
         Lemma cases_check_{arm} : forallb check_{arm} Cases_{arm}.cases_{arm} = true.\n\
         Proof. exact Cases_{arm}.check_{arm}_all. Qed.\n"
    ));
    out
}
