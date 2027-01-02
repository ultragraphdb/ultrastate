// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Step_reads_<Arm>.v` using `UltraStep.Step.reads_script`.

use std::collections::BTreeSet;

use super::helpers::{arrival_message_for, format_instance_expr, format_z, rocq_raw_type, HEADER};
use crate::{CoreDomains, CoreShape, FieldDomain, RustGenError};

fn event_and_hyp(shape: &CoreShape, arm: &str, arg_names: &[String]) -> (String, String) {
    if let Some(msg_ctor) = arrival_message_for(shape, arm) {
        let m_expr = if arg_names.is_empty() {
            msg_ctor.to_owned()
        } else {
            format!("({msg_ctor} {})", arg_names.join(" "))
        };
        (
            format!("(of_message {m_expr})"),
            format!("MessageOK {m_expr}"),
        )
    } else {
        let e_expr = if arg_names.is_empty() {
            arm.to_owned()
        } else {
            format!("({arm} {})", arg_names.join(" "))
        };
        let pred = if shape.is_cluster() {
            "LocalEventOK"
        } else {
            "EventOK"
        };
        (e_expr.clone(), format!("{pred} {e_expr}"))
    }
}

pub(super) fn emit_step_reads_v(
    shape: &CoreShape,
    domains: &CoreDomains,
    arm: &str,
    reads: &BTreeSet<String>,
) -> Result<String, RustGenError> {
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let ev_args = domains.event_args(arm).unwrap_or(&[]);
    let arg_binders: Vec<String> = ev_args
        .iter()
        .map(|(a, d)| format!("(a_{a} : {})", rocq_raw_type(d)))
        .collect();
    let arg_names: Vec<String> = ev_args.iter().map(|(a, _)| format!("a_{a}")).collect();
    let (ev_expr, ev_hyp) = event_and_hyp(shape, arm, &arg_names);
    let mut agree_hyps = Vec::new();
    let mut concls = vec![format!("out (Step s {ev_expr}) = out (Step t {ev_expr})")];
    for (fname, fdom) in node_fields {
        if reads.contains(fname) {
            agree_hyps.push(agree_prop(fname, fdom));
            concls.push(eq_after_prop(fname, fdom, &ev_expr));
        } else {
            concls.push(kept_after_prop(fname, fdom, &ev_expr));
        }
    }
    let binders = if arg_binders.is_empty() {
        "(s t : Node)".to_owned()
    } else {
        format!("(s t : Node) {}", arg_binders.join(" "))
    };
    let hyps = if agree_hyps.is_empty() {
        format!("NodeOK s -> NodeOK t -> {ev_hyp} ->")
    } else {
        format!(
            "NodeOK s -> NodeOK t -> {ev_hyp} ->\n  {} ->",
            agree_hyps.join(" ->\n  ")
        )
    };
    let instance = format_instance_expr(shape, domains)?;
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec Names.\n\
         Open Scope Z_scope.\n\n\
         Local Instance _inst : Constants := {instance}.\n\n\
         Lemma Step_reads_{arm} : forall {binders},\n\
           {hyps}\n\
           {}.\n\
         Proof.\n\
           intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.\n\
           repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.\n\
           reads_script s t dom_tac.\n\
         Qed.\n",
        concls.join(" /\\\n  ")
    ));
    Ok(out)
}

fn agree_prop(fname: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(forall x, {} <= x <= {} -> {fname} s x = {fname} t x)",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {} <= x <= {} -> forall y, {} <= y <= {} -> {fname} s x y = {fname} t x y)",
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
        | FieldDomain::Table { .. } => format!("{fname} s = {fname} t"),
    }
}

fn eq_after_prop(fname: &str, dom: &FieldDomain, ev: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(forall x, {} <= x <= {} -> {fname} (node (Step s {ev})) x = {fname} (node (Step t {ev})) x)",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {} <= x <= {} -> forall y, {} <= y <= {} -> {fname} (node (Step s {ev})) x y = {fname} (node (Step t {ev})) x y)",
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
        | FieldDomain::Table { .. } => {
            format!("{fname} (node (Step s {ev})) = {fname} (node (Step t {ev}))")
        }
    }
}

fn kept_after_prop(fname: &str, dom: &FieldDomain, ev: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, .. } | FieldDomain::Set { lo, hi } => format!(
            "(forall x, {} <= x <= {} -> kept_or_same ({fname} s x) ({fname} (node (Step s {ev})) x) ({fname} t x) ({fname} (node (Step t {ev})) x))",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "(forall x, {} <= x <= {} -> forall y, {} <= y <= {} -> kept_or_same ({fname} s x y) ({fname} (node (Step s {ev})) x y) ({fname} t x y) ({fname} (node (Step t {ev})) x y))",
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
        | FieldDomain::Table { .. } => format!(
            "kept_or_same ({fname} s) ({fname} (node (Step s {ev}))) ({fname} t) ({fname} (node (Step t {ev})))"
        ),
    }
}
