// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Step_index.v` using `UltraStep.Step.index_script`.

use super::helpers::{arrival_message_for, format_instance_expr, format_z, rocq_raw_type, HEADER};
use crate::{CoreDomains, CoreShape, FieldDomain, RustGenError};

pub(super) fn emit_step_index_v(
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Result<String, RustGenError> {
    let node_fields = domains
        .record_fields("Node")
        .ok_or_else(|| RustGenError::at("Node", "missing Node domains"))?;
    let instance = format_instance_expr(shape, domains)?;
    let goals = collect_index_goals(shape, domains, node_fields);
    let mut out = String::from(HEADER);
    out.push_str(&format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec Names.\n\
         Open Scope Z_scope.\n\n\
         Local Instance _inst : Constants := {instance}.\n\n"
    ));
    if goals.is_empty() {
        out.push_str("Lemma Step_index : True.\nProof. exact I. Qed.\n");
    } else {
        for g in goals {
            out.push_str(&g);
            out.push('\n');
        }
    }
    Ok(out)
}

fn collect_index_goals(
    shape: &CoreShape,
    domains: &CoreDomains,
    node_fields: &[(String, FieldDomain)],
) -> Vec<String> {
    let mut goals = Vec::new();
    for v in shape.event().variants() {
        let ev_args = domains.event_args(v.name()).unwrap_or(&[]);
        if ev_args.is_empty() {
            continue;
        }
        for (aname, adom) in ev_args {
            let FieldDomain::IntRange { lo, hi, extra } = adom else {
                continue;
            };
            if extra.is_some_and(|c| c < *lo || c > *hi) {
                continue;
            }
            let Some((flo, fhi)) = node_fields.iter().find_map(|(_, fd)| match fd {
                FieldDomain::Fun {
                    lo: flo, hi: fhi, ..
                }
                | FieldDomain::Set { lo: flo, hi: fhi }
                | FieldDomain::Table {
                    lo: flo, hi: fhi, ..
                }
                | FieldDomain::Set2D {
                    outer_lo: flo,
                    outer_hi: fhi,
                    ..
                } if lo >= flo && hi <= fhi => Some((*flo, *fhi)),
                FieldDomain::Fun { .. }
                | FieldDomain::Set { .. }
                | FieldDomain::Table { .. }
                | FieldDomain::Set2D { .. }
                | FieldDomain::IntRange { .. }
                | FieldDomain::Bool
                | FieldDomain::Enum(_)
                | FieldDomain::Record(_)
                | FieldDomain::Inductive(_)
                | FieldDomain::Seq { .. }
                | FieldDomain::OptRecord { .. } => None,
            }) else {
                continue;
            };
            let arg_binders: Vec<String> = ev_args
                .iter()
                .map(|(a, d)| format!("(a_{a} : {})", rocq_raw_type(d)))
                .collect();
            let arg_names: Vec<String> = ev_args.iter().map(|(a, _)| format!("a_{a}")).collect();
            let hyp = if let Some(msg_ctor) = arrival_message_for(shape, v.name()) {
                format!("MessageOK ({msg_ctor} {})", arg_names.join(" "))
            } else {
                let pred = if shape.is_cluster() {
                    "LocalEventOK"
                } else {
                    "EventOK"
                };
                format!("{pred} ({} {})", v.name(), arg_names.join(" "))
            };
            goals.push(format!(
                "Lemma Step_index_{}_{aname} : forall {},\n  {hyp} -> {} <= a_{aname} <= {}.\n\
                 Proof.\n  intros. unfold_domains. cbn in *. index_script.\nQed.\n",
                v.name(),
                arg_binders.join(" "),
                format_z(flo),
                format_z(fhi)
            ));
        }
    }
    goals
}
