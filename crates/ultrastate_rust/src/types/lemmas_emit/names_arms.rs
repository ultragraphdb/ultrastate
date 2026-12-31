// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Per-arm `keys_<Arm>`, `matches_<Arm>`, `differ_<Arm>`, and `check_<Arm>` emission for
//! `Names.v`.

use std::collections::BTreeSet;

use super::helpers::{
    eqb_for_domain, format_z, key_part_rocq_type, tuple_expr, tuple_type, val_list_for_domain,
};
use crate::{ArmCasePlan, CoreDomains, CoreShape, FieldDomain, PrintedSpec, RustGenError};

pub(super) fn emit_arm_names(
    out: &mut String,
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
    plan: &ArmCasePlan,
    reads: &BTreeSet<String>,
) -> Result<(), RustGenError> {
    let arm = plan.arm();
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let ev_args = domains.event_args(arm).unwrap_or(&[]);
    let (part_names, part_types, part_lists, match_checks) =
        collect_arm_key_parts(spec, domains, node_fields, ev_args, reads)?;
    let key_ty = tuple_type(&part_types);
    let mut keys_body = format!("[{}]", tuple_expr(&part_names));
    for (pname, plist) in part_names.iter().zip(part_lists.iter()).rev() {
        keys_body = format!("flat_map (fun {pname} => {keys_body}) {plist}");
    }
    out.push_str(&format!(
        "Definition keys_{arm} : list ({key_ty}) :=\n  {keys_body}.\n"
    ));
    let ev_pat_vars: Vec<String> = ev_args.iter().map(|(a, _)| format!("ev_{a}")).collect();
    let pat = if ev_pat_vars.is_empty() {
        arm.to_owned()
    } else {
        format!("{arm} {}", ev_pat_vars.join(" "))
    };
    let wildcard = if shape.event().variants().len() > 1 {
        "\n  | _ => false"
    } else {
        ""
    };
    let match_rhs = if match_checks.is_empty() {
        "true".to_owned()
    } else {
        match_checks.join(" && ")
    };
    let k_bind = if part_names.is_empty() {
        "_".to_owned()
    } else {
        format!("'{}", tuple_expr(&part_names))
    };
    out.push_str(&format!(
        "Definition matches_{arm} (k : {key_ty}) (c : Node * Event) : bool :=\n  \
         let {k_bind} := k in\n  \
         match snd c with\n  | {pat} => {match_rhs}{wildcard}\n  end.\n"
    ));
    let diff_checks: Vec<String> = node_fields
        .iter()
        .filter(|(f, d)| !reads.contains(f) && d.has_at_least_two_values(domains))
        .map(|(f, d)| differ_field_expr(f, d))
        .collect();
    let diff_rhs = if diff_checks.is_empty() {
        "true".to_owned()
    } else {
        diff_checks.join(" && ")
    };
    out.push_str(&format!(
        "Definition differ_{arm} (c c' : Node * Event) : bool :=\n  {diff_rhs}.\n\
         Definition check_{arm} (entry : (Node * Event) * NodeOut) : bool :=\n  \
         let '((s, e), r) := entry in node_out_eqb (Step s e) r.\n\n"
    ));
    Ok(())
}

type KeyParts = (Vec<String>, Vec<String>, Vec<String>, Vec<String>);

fn collect_arm_key_parts(
    spec: &PrintedSpec,
    domains: &CoreDomains,
    node_fields: &[(String, FieldDomain)],
    ev_args: &[(String, FieldDomain)],
    reads: &BTreeSet<String>,
) -> Result<KeyParts, RustGenError> {
    let mut part_names = Vec::new();
    let mut part_types = Vec::new();
    let mut part_lists = Vec::new();
    let mut match_checks = Vec::new();
    for (fname, fdom) in node_fields {
        if !reads.contains(fname) {
            continue;
        }
        let pname = format!("k_{fname}");
        part_types.push(key_part_rocq_type(fdom));
        part_lists.push(val_list_for_domain(spec, domains, fdom)?);
        match_checks.push(match_field_expr(fname, fdom, &pname));
        part_names.push(pname);
    }
    for (aname, adom) in ev_args {
        let pname = format!("ke_{aname}");
        part_types.push(key_part_rocq_type(adom));
        part_lists.push(val_list_for_domain(spec, domains, adom)?);
        match_checks.push(match_arg_expr(&pname, adom, &format!("ev_{aname}")));
        part_names.push(pname);
    }
    Ok((part_names, part_types, part_lists, match_checks))
}

fn match_field_expr(fname: &str, dom: &FieldDomain, pname: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, value } => format!(
            "list_eqb {} (map (fun x => {fname} (fst c) x) (zr {} {})) {pname}",
            eqb_for_domain(value),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "list_eqb Bool.eqb (map (fun x => {fname} (fst c) x) (zr {} {})) {pname}",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "list_eqb (list_eqb Bool.eqb) (map (fun x => map (fun y => {fname} (fst c) x y) (zr {} {})) (zr {} {})) {pname}",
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
            format!("{} ({fname} (fst c)) {pname}", eqb_for_domain(dom))
        }
    }
}

fn match_arg_expr(pname: &str, dom: &FieldDomain, ev_var: &str) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, value } => format!(
            "list_eqb {} (map {ev_var} (zr {} {})) {pname}",
            eqb_for_domain(value),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "list_eqb Bool.eqb (map {ev_var} (zr {} {})) {pname}",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "list_eqb (list_eqb Bool.eqb) (map (fun x => map ({ev_var} x) (zr {} {})) (zr {} {})) {pname}",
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
        | FieldDomain::Table { .. } => format!("{} {ev_var} {pname}", eqb_for_domain(dom)),
    }
}

fn differ_field_expr(fname: &str, dom: &FieldDomain) -> String {
    match dom {
        FieldDomain::Fun { lo, hi, value } => format!(
            "forallb (fun x => negb ({} ({fname} (fst c) x) ({fname} (fst c') x))) (zr {} {})",
            eqb_for_domain(value),
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set { lo, hi } => format!(
            "forallb (fun x => negb (Bool.eqb ({fname} (fst c) x) ({fname} (fst c') x))) (zr {} {})",
            format_z(*lo),
            format_z(*hi)
        ),
        FieldDomain::Set2D {
            outer_lo,
            outer_hi,
            inner_lo,
            inner_hi,
        } => format!(
            "forallb (fun x => forallb (fun y => negb (Bool.eqb ({fname} (fst c) x y) ({fname} (fst c') x y))) (zr {} {})) (zr {} {})",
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
            format!(
                "negb ({} ({fname} (fst c)) ({fname} (fst c')))",
                eqb_for_domain(dom)
            )
        }
    }
}
