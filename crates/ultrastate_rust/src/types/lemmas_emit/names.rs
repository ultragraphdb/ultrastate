// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Names.v`: `Same` instances, `node_eqb`, `node_out_eqb`, `unfold_spec`, and
//! `unfold_domains`.

use std::collections::{BTreeMap, BTreeSet};

use super::helpers::{domain_has_same, eqb_for_domain, format_instance_expr, format_z, HEADER};
use super::names_arms::emit_arm_names;
use crate::{
    ArmCasePlan, CoreDomains, CoreShape, FieldDomain, PrintedDef, PrintedSpec, RustGenError,
};

const PROOF_PREFIX: &str = "Proof.Spec.";

pub(super) fn emit_names_v(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    expected_reads: &BTreeMap<String, BTreeSet<String>>,
    plans: &[ArmCasePlan],
) -> Result<String, RustGenError> {
    let mut out = String::from(HEADER);
    out.push_str(
        "From Stdlib Require Import ZArith List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables.\n\
         From UltraStep Require Import Step Cover.\n\
         From Proof Require Import Spec.\n\
         Import ListNotations.\n\
         Open Scope Z_scope.\n\n",
    );
    let emitted_eqb = emit_same_instances(&mut out, domains);
    emit_unfold_tactics(&mut out, spec, shape, domains);
    let instance = format_instance_expr(shape, domains)?;
    out.push_str(&format!(
        "Local Instance _inst : Constants := {instance}.\n\n"
    ));
    emit_node_eqb(&mut out, shape, domains, &emitted_eqb)?;
    for plan in plans {
        let arm = plan.arm();
        let reads = expected_reads
            .get(arm)
            .ok_or_else(|| RustGenError::at(arm, "missing expected read set"))?;
        emit_arm_names(&mut out, spec, shape, domains, plan, reads)?;
    }
    Ok(out)
}

fn emit_same_instances(out: &mut String, domains: &CoreDomains) -> BTreeSet<String> {
    let mut emitted = BTreeSet::new();
    for (name, variants) in domains.all_enums() {
        let arms: Vec<String> = variants
            .iter()
            .map(|v| format!("| {v}, {v} => true"))
            .collect();
        let wildcard = if variants.len() > 1 {
            " | _, _ => false"
        } else {
            ""
        };
        out.push_str(&format!(
            "Definition core_{name}_eqb (a b : {name}) : bool :=\n  match a, b with {} {wildcard} end.\n\
             #[global] Instance same_{name} : Same core_{name}_eqb.\n\
             Proof. same_script. Qed.\n\n",
            arms.join(" ")
        ));
        let _ins = emitted.insert(name.clone());
    }
    let mut progress = true;
    while progress {
        progress = try_emit_records(out, domains, &mut emitted)
            || try_emit_inductives(out, domains, &mut emitted);
    }
    emitted
}

fn try_emit_records(
    out: &mut String,
    domains: &CoreDomains,
    emitted: &mut BTreeSet<String>,
) -> bool {
    let mut progress = false;
    for (name, fields) in domains.all_records() {
        if name == "Node"
            || emitted.contains(name)
            || !fields.iter().all(|(_, d)| domain_has_same(d, domains))
            || !deps_ready(fields, emitted)
        {
            continue;
        }
        let eqs: Vec<String> = fields
            .iter()
            .map(|(f, d)| format!("{} ({f} a) ({f} b)", eqb_for_domain(d)))
            .collect();
        let body = if eqs.is_empty() {
            "true".to_owned()
        } else {
            eqs.join(" && ")
        };
        out.push_str(&format!(
            "Definition core_{name}_eqb (a b : {name}) : bool := {body}.\n\
             #[global] Instance same_{name} : Same core_{name}_eqb.\n\
             Proof. same_script. Qed.\n\n"
        ));
        let _ins = emitted.insert(name.clone());
        progress = true;
    }
    progress
}

fn try_emit_inductives(
    out: &mut String,
    domains: &CoreDomains,
    emitted: &mut BTreeSet<String>,
) -> bool {
    let mut progress = false;
    for (name, variants) in domains.all_inductives() {
        if name == "Event"
            || emitted.contains(name)
            || !variants
                .iter()
                .all(|(_, ps)| ps.iter().all(|(_, d)| domain_has_same(d, domains)))
            || !variants.iter().all(|(_, ps)| deps_ready(ps, emitted))
        {
            continue;
        }
        let arms: Vec<String> = variants.iter().map(|(v, ps)| ind_eqb_arm(v, ps)).collect();
        let wildcard = if variants.len() > 1 {
            " | _, _ => false"
        } else {
            ""
        };
        out.push_str(&format!(
            "Definition core_{name}_eqb (a b : {name}) : bool :=\n  match a, b with {}{wildcard} end.\n\
             #[global] Instance same_{name} : Same core_{name}_eqb.\n\
             Proof. same_script. Qed.\n\n",
            arms.join(" ")
        ));
        let _ins = emitted.insert(name.clone());
        progress = true;
    }
    progress
}

fn ind_eqb_arm(vname: &str, args: &[(String, FieldDomain)]) -> String {
    if args.is_empty() {
        return format!("| {vname}, {vname} => true");
    }
    let la: Vec<String> = (0..args.len()).map(|i| format!("a{i}")).collect();
    let lb: Vec<String> = (0..args.len()).map(|i| format!("b{i}")).collect();
    let eqs: Vec<String> = args
        .iter()
        .enumerate()
        .map(|(i, (_, d))| format!("{} a{i} b{i}", eqb_for_domain(d)))
        .collect();
    format!(
        "| {vname} {}, {vname} {} => {}",
        la.join(" "),
        lb.join(" "),
        eqs.join(" && ")
    )
}

fn deps_ready(fields: &[(String, FieldDomain)], ready: &BTreeSet<String>) -> bool {
    fields.iter().all(|(_, d)| dom_deps_ready(d, ready))
}

fn dom_deps_ready(dom: &FieldDomain, ready: &BTreeSet<String>) -> bool {
    match dom {
        FieldDomain::IntRange { .. } | FieldDomain::Bool | FieldDomain::Enum(_) => true,
        FieldDomain::Record(n) | FieldDomain::OptRecord { record: n, .. } => {
            n != "Node" && ready.contains(n)
        }
        FieldDomain::Inductive(n) => ready.contains(n),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            dom_deps_ready(elem, ready)
        }
        FieldDomain::Fun { .. } | FieldDomain::Set { .. } | FieldDomain::Set2D { .. } => false,
    }
}

fn collect_skip_fields(domains: &CoreDomains) -> BTreeSet<String> {
    let mut skip = BTreeSet::new();
    for fs in domains.all_records().values() {
        for (f, _) in fs {
            let _ins = skip.insert(f.clone());
        }
    }
    let _no = skip.insert("node".to_owned());
    let _ou = skip.insert("out".to_owned());
    skip
}

fn emit_unfold_tactics(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) {
    let skip = collect_skip_fields(domains);
    let mut spec_defs = Vec::new();
    let mut spec_seen = BTreeSet::new();
    for root in ["Step", "InitNode"] {
        if spec_seen.insert(root.to_owned()) {
            spec_defs.push(root.to_owned());
        }
    }
    collect_reachable_defs(
        spec,
        shape.step_body(),
        false,
        &skip,
        &mut spec_seen,
        &mut spec_defs,
    );
    collect_reachable_defs(
        spec,
        shape.init_body(),
        false,
        &skip,
        &mut spec_seen,
        &mut spec_defs,
    );
    let mut dom_defs = Vec::new();
    let mut dom_seen = BTreeSet::new();
    let roots = [
        "NodeOK",
        "EventOK",
        "LocalEventOK",
        "MessageOK",
        "of_message",
        "Assumptions",
    ];
    for root in roots.into_iter().chain(
        spec.iter()
            .filter_map(|(n, _)| n.ends_with("OK").then_some(n)),
    ) {
        if let Some(PrintedDef::Definition { body, .. }) = spec.get(root) {
            if dom_seen.insert(root.to_owned()) {
                dom_defs.push(root.to_owned());
            }
            collect_reachable_defs(spec, body, true, &skip, &mut dom_seen, &mut dom_defs);
        }
    }
    out.push_str(&format!(
        "Ltac unfold_spec := repeat (progress unfold {} in *).\n\
         Ltac unfold_domains := repeat (progress unfold {} in *).\n\n",
        spec_defs.join(", "),
        dom_defs.join(", ")
    ));
}

fn collect_reachable_defs(
    spec: &PrintedSpec,
    term: &crate::AstTerm,
    include_prop: bool,
    skip: &BTreeSet<String>,
    seen: &mut BTreeSet<String>,
    order: &mut Vec<String>,
) {
    let mut idents = Vec::new();
    term.collect_idents(&mut idents);
    for id in idents {
        let Some(short) = id.strip_prefix(PROOF_PREFIX) else {
            continue;
        };
        if skip.contains(short) || seen.contains(short) {
            continue;
        }
        let Some(PrintedDef::Definition { body, ty, .. }) = spec.get(short) else {
            continue;
        };
        if !include_prop && is_prop_ty(ty) {
            continue;
        }
        let _ins = seen.insert(short.to_owned());
        order.push(short.to_owned());
        collect_reachable_defs(spec, body, include_prop, skip, seen, order);
    }
}

fn is_prop_ty(ty: &crate::AstTerm) -> bool {
    let mut cur = ty;
    while let crate::AstTerm::Forall { body, .. } = cur {
        cur = body;
    }
    matches!(cur, crate::AstTerm::Sort(s) if s == "Prop")
}

fn emit_node_eqb(
    out: &mut String,
    shape: &CoreShape,
    domains: &CoreDomains,
    emitted_eqb: &BTreeSet<String>,
) -> Result<(), RustGenError> {
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    for (fname, fdom) in node_fields {
        verify_eqb_available(fname, fdom, emitted_eqb)?;
    }
    let eqs: Vec<String> = node_fields
        .iter()
        .map(|(f, d)| field_eq_expr(f, d, "a", "b"))
        .collect();
    out.push_str(&format!(
        "Definition node_eqb (a b : Node) : bool :=\n  {}.\n",
        eqs.join(" && ")
    ));
    let out_elem = shape.out_elem_type();
    let elem_eq = if out_elem == "Node" {
        "node_eqb".to_owned()
    } else if emitted_eqb.contains(out_elem) {
        format!("core_{out_elem}_eqb")
    } else {
        return Err(RustGenError::at(
            out_elem,
            format!("no decidable `core_{out_elem}_eqb` for `NodeOut.out`"),
        ));
    };
    out.push_str(&format!(
        "Definition node_out_eqb (a b : NodeOut) : bool :=\n  node_eqb (node a) (node b) && list_eqb {elem_eq} (out a) (out b).\n\n"
    ));
    Ok(())
}

fn verify_eqb_available(
    place: &str,
    dom: &FieldDomain,
    emitted: &BTreeSet<String>,
) -> Result<(), RustGenError> {
    match dom {
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Set { .. }
        | FieldDomain::Set2D { .. } => Ok(()),
        FieldDomain::Fun { value, .. } => verify_eqb_available(place, value, emitted),
        FieldDomain::Seq { elem, .. } | FieldDomain::Table { elem, .. } => {
            verify_eqb_available(place, elem, emitted)
        }
        FieldDomain::Enum(n)
        | FieldDomain::Record(n)
        | FieldDomain::OptRecord { record: n, .. }
        | FieldDomain::Inductive(n) => {
            if n == "Node" || emitted.contains(n) {
                Ok(())
            } else {
                Err(RustGenError::at(
                    place,
                    format!("type `{n}` has no decidable `core_{n}_eqb`"),
                ))
            }
        }
    }
}

fn field_eq_expr(fname: &str, dom: &FieldDomain, lhs: &str, rhs: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, value } => format!(
            "forallb (fun x => {} ({fname} {lhs} x) ({fname} {rhs} x)) (zr {} {})",
            eqb_for_domain(value),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "forallb (fun x => Bool.eqb ({fname} {lhs} x) ({fname} {rhs} x)) (zr {} {})",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "forallb (fun x => forallb (fun y => Bool.eqb ({fname} {lhs} x y) ({fname} {rhs} x y)) (zr {} {})) (zr {} {})",
            format_z(*inner_lo),
            format_z(*inner_hi),
            format_z(*outer_lo),
            format_z(*outer_hi)
        ),
        FieldDomain::IntRange { .. }
        | FieldDomain::Bool
        | FieldDomain::Enum(_)
        | FieldDomain::Record(_)
        | FieldDomain::OptRecord { .. }
        | FieldDomain::Inductive(_)
        | FieldDomain::Seq { .. }
        | FieldDomain::Table { .. } => {
            format!("{} ({fname} {lhs}) ({fname} {rhs})", eqb_for_domain(dom))
        }
    }
}
