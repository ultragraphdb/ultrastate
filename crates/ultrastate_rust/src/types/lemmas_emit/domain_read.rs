// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Domain_read.v` using `UltraStep.Step.domain_script`.

use std::collections::{BTreeMap, BTreeSet};

use super::helpers::{domain_prop_for, format_instance_expr, format_z, HEADER};
use crate::{AstTerm, CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError};

pub(super) fn emit_domain_read_v(
    spec: &PrintedSpec,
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
    let node_subset = record_subset_fields(spec, "NodeOK");
    let node_conj = conj_of_fields(node_fields, "s", &node_subset);
    out.push_str(&format!(
        "Lemma Domain_read_Node : forall (s : Node),\n\
           NodeOK s <-> ({node_conj}).\n\
         Proof.\n  intros s. unfold_domains. cbn. domain_script.\nQed.\n\n"
    ));
    let out_elem = shape.out_elem_type();
    if out_elem != "Node" && !(shape.is_cluster() && out_elem == "Message") {
        let out_pred = format!("{out_elem}OK");
        if let Some(fields) = domains.record_fields(out_elem) {
            let out_subset = record_subset_fields(spec, &out_pred);
            let conj = conj_of_fields(fields, "rec_val", &out_subset);
            out.push_str(&format!(
                "Lemma Domain_read_{out_elem} : forall (rec_val : {out_elem}),\n\
                   {out_pred} rec_val <-> ({conj}).\n\
                 Proof.\n  intros rec_val. unfold_domains. cbn. domain_script.\nQed.\n\n"
            ));
        } else if let Some(variants) = domains.all_inductives().get(out_elem) {
            emit_inductive_domain_read(&mut out, spec, out_elem, variants, &out_pred);
        }
    }
    if shape.is_cluster() {
        emit_cluster_event_reads(&mut out, spec, shape, domains);
    } else {
        let ev_vars = collect_event_vars(shape, domains, false);
        emit_event_domain_read(&mut out, spec, shape, &ev_vars, "EventOK");
    }
    Ok(out)
}

fn emit_cluster_event_reads(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) {
    let ev_vars = collect_event_vars(shape, domains, true);
    emit_event_domain_read(out, spec, shape, &ev_vars, "LocalEventOK");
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
        emit_inductive_domain_read(out, spec, "Message", &msg_vars, "MessageOK");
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

fn conj_of_fields(
    fields: &[(String, FieldDomain)],
    var: &str,
    subset_fields: &BTreeSet<String>,
) -> String {
    let parts: Vec<String> = fields
        .iter()
        .map(|(f, d)| {
            if subset_fields.contains(f) {
                if let FieldDomain::Set { lo, hi } = d {
                    return format!(
                        "SubsetOf (zr {} {}) ({f} {var})",
                        format_z(*lo),
                        format_z(*hi)
                    );
                }
            }
            domain_prop_for(&format!("{f} {var}"), d)
        })
        .collect();
    if parts.is_empty() {
        "True".to_owned()
    } else {
        parts.join(" /\\ ")
    }
}

fn short_ident(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

fn term_target_name(term: &AstTerm, env: &BTreeMap<String, String>) -> Option<String> {
    match term {
        AstTerm::Ident(name) => {
            let s = short_ident(name);
            Some(env.get(s).cloned().unwrap_or_else(|| s.to_owned()))
        }
        AstTerm::App { head, args, .. } => {
            if args.len() == 1 {
                if let AstTerm::Ident(field) = head.as_ref() {
                    return Some(short_ident(field).to_owned());
                }
            }
            None
        }
        AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fun { .. }
        | AstTerm::Forall { .. }
        | AstTerm::Let { .. }
        | AstTerm::Match { .. }
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => None,
    }
}

fn collect_subset_targets(
    term: &AstTerm,
    spec: &PrintedSpec,
    visited: &mut BTreeSet<String>,
    env: &BTreeMap<String, String>,
    out: &mut BTreeSet<String>,
) {
    match term {
        AstTerm::App { head, args, .. } => {
            if let AstTerm::Ident(name) = head.as_ref() {
                let s = short_ident(name);
                if s == "SubsetOf" && args.len() >= 2 {
                    if let Some(last) = args.last() {
                        if let Some(target) = term_target_name(last.term(), env) {
                            let _ins = out.insert(target);
                        }
                    }
                } else if visited.insert(s.to_owned()) {
                    if let Some(PrintedDef::Definition { body, .. }) = spec.get(s) {
                        let (params, inner) = strip_fun_binders(body);
                        let mut sub_env = BTreeMap::new();
                        for (param, arg) in params.iter().zip(args.iter()) {
                            if let Some(target) = term_target_name(arg.term(), env) {
                                let _prev = sub_env.insert(param.clone(), target);
                            }
                        }
                        collect_subset_targets(inner, spec, visited, &sub_env, out);
                    }
                    let _rm = visited.remove(s);
                }
            }
            collect_subset_targets(head, spec, visited, env, out);
            for arg in args {
                collect_subset_targets(arg.term(), spec, visited, env, out);
            }
        }
        AstTerm::Fun { body, .. } | AstTerm::Forall { body, .. } => {
            collect_subset_targets(body, spec, visited, env, out);
        }
        AstTerm::Let { value, body, .. } => {
            collect_subset_targets(value, spec, visited, env, out);
            collect_subset_targets(body, spec, visited, env, out);
        }
        AstTerm::Match {
            scrutinee,
            branches,
            ..
        } => {
            collect_subset_targets(scrutinee, spec, visited, env, out);
            for branch in branches {
                collect_subset_targets(branch.body(), spec, visited, env, out);
            }
        }
        AstTerm::Ident(_)
        | AstTerm::Int(_)
        | AstTerm::BigInt(_)
        | AstTerm::Bool(_)
        | AstTerm::Fix { .. }
        | AstTerm::Sort(_) => {}
    }
}

fn strip_fun_binders(mut term: &AstTerm) -> (Vec<String>, &AstTerm) {
    let mut params = Vec::new();
    while let AstTerm::Fun { binders, body } = term {
        for b in binders {
            params.push(b.name().to_owned());
        }
        term = body.as_ref();
    }
    (params, term)
}

fn record_subset_fields(spec: &PrintedSpec, pred: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Some(PrintedDef::Definition { body, .. }) = spec.get(pred) else {
        return out;
    };
    let (_, inner) = strip_fun_binders(body);
    let mut visited = BTreeSet::new();
    let _ins = visited.insert(pred.to_owned());
    collect_subset_targets(inner, spec, &mut visited, &BTreeMap::new(), &mut out);
    out
}

pub(crate) fn variant_subset_indices(
    spec: &PrintedSpec,
    pred: &str,
    vname: &str,
) -> BTreeSet<usize> {
    let mut indices = BTreeSet::new();
    let Some(PrintedDef::Definition { body, .. }) = spec.get(pred) else {
        return indices;
    };
    let (_, inner) = strip_fun_binders(body);
    let AstTerm::Match { branches, .. } = inner else {
        return indices;
    };
    let Some(branch) = branches
        .iter()
        .find(|b| short_ident(b.constructor()) == vname)
    else {
        return indices;
    };
    let mut targets = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let _ins = visited.insert(pred.to_owned());
    collect_subset_targets(
        branch.body(),
        spec,
        &mut visited,
        &BTreeMap::new(),
        &mut targets,
    );
    for (idx, binder) in branch.binders().iter().enumerate() {
        if targets.contains(binder) {
            let _idx = indices.insert(idx);
        }
    }
    indices
}

fn emit_event_domain_read(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    local_vars: &[(String, Vec<(String, FieldDomain)>)],
    pred: &str,
) {
    let mut arms = Vec::with_capacity(shape.event().variants().len());
    for v in shape.event().variants() {
        if let Some((_, args)) = local_vars.iter().find(|(n, _)| n == v.name()) {
            let subset_indices = variant_subset_indices(spec, pred, v.name());
            arms.push(match_arm_prop(v.name(), args, &subset_indices));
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
    spec: &PrintedSpec,
    ty_name: &str,
    variants: &[(String, Vec<(String, FieldDomain)>)],
    pred: &str,
) {
    let arms: Vec<String> = variants
        .iter()
        .map(|(vname, args)| {
            let subset_indices = variant_subset_indices(spec, pred, vname);
            match_arm_prop(vname, args, &subset_indices)
        })
        .collect();
    out.push_str(&format!(
        "Lemma Domain_read_{pred} : forall (m : {ty_name}),\n\
           {pred} m <-> (match m with {} end).\n\
         Proof.\n  intros m. destruct m; unfold_domains; cbn; domain_script.\nQed.\n\n",
        arms.join(" ")
    ));
}

fn match_arm_prop(
    vname: &str,
    args: &[(String, FieldDomain)],
    subset_indices: &BTreeSet<usize>,
) -> String {
    let names: Vec<String> = args.iter().map(|(a, _)| format!("a_{a}")).collect();
    let props: Vec<String> = args
        .iter()
        .enumerate()
        .map(|(idx, (a, d))| {
            if subset_indices.contains(&idx) {
                if let FieldDomain::Set { lo, hi } = d {
                    return format!("SubsetOf (zr {} {}) a_{a}", format_z(*lo), format_z(*hi));
                }
            }
            domain_prop_for(&format!("a_{a}"), d)
        })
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

/// Ensures every `Set`-typed (`Z -> bool`) event argument is constrained by `SubsetOf` in
/// `EventOK`/`LocalEventOK`/`MessageOK` so intensional `mem [...]` proofs need no axioms.
pub(crate) fn validate_event_set_subset_of(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<(), RustGenError> {
    for variant in shape.event().variants() {
        let arm = variant.name();
        let Some(args) = domains.event_args(arm) else {
            continue;
        };
        let (pred, ctor) = match super::helpers::arrival_message_for(shape, arm) {
            Some(msg_ctor) => ("MessageOK", msg_ctor),
            None if shape.is_cluster() => ("LocalEventOK", arm),
            None => ("EventOK", arm),
        };
        let subset_indices = variant_subset_indices(spec, pred, ctor);
        for (idx, (aname, adom)) in args.iter().enumerate() {
            if matches!(adom, FieldDomain::Set { .. }) && !subset_indices.contains(&idx) {
                return Err(RustGenError::at(
                    arm,
                    format!(
                        "Set-typed event argument `{aname}` must be constrained by `SubsetOf` in `{pred}`"
                    ),
                ));
            }
        }
    }
    Ok(())
}
