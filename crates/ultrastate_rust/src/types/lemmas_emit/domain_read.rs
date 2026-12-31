// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Domain_read.v` using `UltraStep.Step.domain_script`.

use super::helpers::{domain_prop_for, format_instance_expr, HEADER};
use crate::{CoreDomains, CoreShape, FieldDomain, RustGenError};

pub(super) fn emit_domain_read_v(
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let instance = format_instance_expr(shape, domains)?;
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec Names.\n\
         Open Scope Z_scope.\n\n\
         Local Instance _inst : Constants := {instance}.\n\n"
    ));
    let node_conj = conj_of_fields(node_fields, "s");
    out.push_str(&format!(
        "Lemma Domain_read_Node : forall (s : Node),\n\
           NodeOK s <-> ({node_conj}).\n\
         Proof.\n  intros s. unfold_domains. cbn. domain_script.\nQed.\n\n"
    ));
    let out_elem = shape.out_elem_type();
    if out_elem != "Node" && !(shape.is_cluster() && out_elem == "Message") {
        if let Some(fields) = domains.record_fields(out_elem) {
            let conj = conj_of_fields(fields, "rec_val");
            out.push_str(&format!(
                "Lemma Domain_read_{out_elem} : forall (rec_val : {out_elem}),\n\
                   {out_elem}OK rec_val <-> ({conj}).\n\
                 Proof.\n  intros rec_val. unfold_domains. cbn. domain_script.\nQed.\n\n"
            ));
        } else if let Some(variants) = domains.all_inductives().get(out_elem) {
            emit_inductive_domain_read(&mut out, out_elem, variants, &format!("{out_elem}OK"));
        }
    }
    if shape.is_cluster() {
        emit_cluster_event_reads(&mut out, shape, domains);
    } else {
        let ev_vars = collect_event_vars(shape, domains, false);
        emit_event_domain_read(&mut out, shape, &ev_vars, "EventOK");
    }
    Ok(out)
}

fn emit_cluster_event_reads(out: &mut String, shape: &CoreShape, domains: &CoreDomains) {
    let ev_vars = collect_event_vars(shape, domains, true);
    emit_event_domain_read(out, shape, &ev_vars, "LocalEventOK");
    if let Some(msg) = shape.message() {
        let msg_vars: Vec<(String, Vec<(String, FieldDomain)>)> = msg
            .variants()
            .iter()
            .filter_map(|v| {
                let ev_ctor = shape.event_map().get(v.name())?;
                let args = domains.event_args(ev_ctor)?.to_vec();
                Some((v.name().to_owned(), args))
            })
            .collect();
        emit_inductive_domain_read(out, "Message", &msg_vars, "MessageOK");
    }
}

fn collect_event_vars(
    shape: &CoreShape,
    domains: &CoreDomains,
    skip_arrivals: bool,
) -> Vec<(String, Vec<(String, FieldDomain)>)> {
    shape
        .event()
        .variants()
        .iter()
        .filter_map(|v| {
            if skip_arrivals && shape.event_map().values().any(|ev| ev == v.name()) {
                return None;
            }
            domains
                .event_args(v.name())
                .map(|args| (v.name().to_owned(), args.to_vec()))
        })
        .collect()
}

fn conj_of_fields(fields: &[(String, FieldDomain)], var: &str) -> String {
    let parts: Vec<String> = fields
        .iter()
        .map(|(f, d)| domain_prop_for(&format!("{f} {var}"), d))
        .collect();
    if parts.is_empty() {
        "True".to_owned()
    } else {
        parts.join(" /\\ ")
    }
}

fn emit_event_domain_read(
    out: &mut String,
    shape: &CoreShape,
    local_vars: &[(String, Vec<(String, FieldDomain)>)],
    pred: &str,
) {
    let mut arms = Vec::with_capacity(shape.event().variants().len());
    for v in shape.event().variants() {
        if let Some((_, args)) = local_vars.iter().find(|(n, _)| n == v.name()) {
            arms.push(match_arm_prop(v.name(), args));
        } else {
            let wilds = vec!["_"; v.params().len()].join(" ");
            let pat = if wilds.is_empty() {
                v.name().to_owned()
            } else {
                format!("{} {wilds}", v.name())
            };
            arms.push(format!("| {pat} => False"));
        }
    }
    out.push_str(&format!(
        "Lemma Domain_read_{pred} : forall (e : Event),\n\
           {pred} e <-> (match e with {} end).\n\
         Proof.\n  intros e. destruct e; unfold_domains; cbn; domain_script.\nQed.\n\n",
        arms.join(" ")
    ));
}

fn emit_inductive_domain_read(
    out: &mut String,
    ty_name: &str,
    variants: &[(String, Vec<(String, FieldDomain)>)],
    pred: &str,
) {
    let arms: Vec<String> = variants
        .iter()
        .map(|(vname, args)| match_arm_prop(vname, args))
        .collect();
    out.push_str(&format!(
        "Lemma Domain_read_{pred} : forall (m : {ty_name}),\n\
           {pred} m <-> (match m with {} end).\n\
         Proof.\n  intros m. destruct m; unfold_domains; cbn; domain_script.\nQed.\n\n",
        arms.join(" ")
    ));
}

fn match_arm_prop(vname: &str, args: &[(String, FieldDomain)]) -> String {
    let names: Vec<String> = args.iter().map(|(a, _)| format!("a_{a}")).collect();
    let props: Vec<String> = args
        .iter()
        .map(|(a, d)| domain_prop_for(&format!("a_{a}"), d))
        .collect();
    let rhs = if props.is_empty() {
        "True".to_owned()
    } else {
        props.join(" /\\ ")
    };
    if names.is_empty() {
        format!("| {vname} => {rhs}")
    } else {
        format!("| {vname} {} => {rhs}", names.join(" "))
    }
}
