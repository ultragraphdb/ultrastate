// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits covering `Names.v` (`EventDomain`, `unfold_spec`, `unfold_domains`, `unfold_hist`)
//! and `Covers.v` (`Covers`, `StateOK`, `Offered`, `Still`).

use std::collections::{BTreeMap, BTreeSet};

use super::gallina_print::render_gallina;
use super::HEADER;
use crate::{
    AstTerm, ClusterSchema, CoreDomains, CoreShape, HistoryField, PrintedCluster, PrintedDef,
    PrintedSpec, RustGenError,
};

const SPEC_PREFIX: &str = "Proof.Spec.";

pub(super) fn emit_names_v(
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> String {
    let event_arms = event_domain_arms(shape, domains);
    let spec_defs = collect_spec_unfolds(spec, shape, domains);
    let dom_defs = collect_domain_unfolds(spec, shape, domains);
    let hist_defs = collect_hist_unfolds(spec, cluster, shape, domains, schema);
    let unfold_tac = |defs: &[String]| {
        if defs.is_empty() {
            "idtac".to_owned()
        } else {
            format!("repeat (progress unfold {} in *)", defs.join(", "))
        }
    };
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\n\
         Definition EventDomain {{C : Constants}} (e : Event) : Prop :=\n  \
           match e with\n  {event_arms}\n  end.\n\n\
         Ltac unfold_spec := {}.\n\
         Ltac unfold_domains := {}.\n\
         Ltac unfold_hist := {}.\n",
        unfold_tac(&spec_defs),
        unfold_tac(&dom_defs),
        unfold_tac(&hist_defs)
    )
}

pub(super) fn emit_covers_v(schema: &ClusterSchema, cluster: &PrintedCluster) -> String {
    let member_q = schema.member_gallina("q");
    let member_p = schema.member_gallina("p");
    let nodes = schema.nodes_field();
    let net = schema.net_field();
    let mut covers_parts = vec![
        format!("(forall q, {member_q} -> NodeEq ({nodes} st2 q) ({nodes} st q))"),
        format!("(forall m, {net} st m -> {net} st2 m)"),
    ];
    for hist in schema.histories() {
        covers_parts.push(history_covers_conjunct(hist));
    }
    let c_var = find_take_constants_var(cluster);
    let mut still_parts = Vec::with_capacity(schema.histories().len());
    for hist in schema.histories() {
        still_parts.push(history_still_conjunct(hist, schema, c_var.as_deref()));
    }
    let still_body = if still_parts.is_empty() {
        "True".to_owned()
    } else {
        still_parts.join(" /\\\n    ")
    };
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\n\
         Definition Covers {{C : Constants}} (st2 st : State) : Prop :=\n  {}.\n\n\
         Definition StateOK {{C : Constants}} (st : State) : Prop :=\n  \
           (forall q, {member_q} -> NodeOK ({nodes} st q)) /\\\n  \
           (forall m, {net} st m -> MessageOK m).\n\n\
         Definition Offered {{C : Constants}} (st : State) (p : Z) (e : Event) : Prop :=\n  \
           LocalEventOK e \\/ exists m, {net} st m /\\ to_of m = p /\\ e = of_message m.\n\n\
         Definition Still {{C : Constants}} (st : State) : Prop :=\n  \
           forall p e, {member_p} -> Offered st p e ->\n  \
           let r := Step ({nodes} st p) e in\n  \
           NodeEq (node r) ({nodes} st p) ->\n  \
           (forall m, In m (out r) -> {net} st m) ->\n  \
           {still_body}.\n",
        covers_parts.join(" /\\\n  ")
    )
}

fn history_covers_conjunct(hist: &HistoryField) -> String {
    let h = hist.name();
    if !hist.is_set() {
        if hist.indices().is_empty() {
            return format!("{h} st2 = {h} st");
        }
        let binds = hist
            .indices()
            .iter()
            .map(|idx| {
                format!(
                    "forall {}, {} -> ",
                    idx.binder(),
                    idx.gallina_pred(idx.binder())
                )
            })
            .collect::<String>();
        let args = hist
            .indices()
            .iter()
            .map(|idx| idx.binder())
            .collect::<Vec<_>>()
            .join(" ");
        return format!("({binds}{h} st2 {args} = {h} st {args})");
    }
    let binds = hist
        .indices()
        .iter()
        .map(|idx| {
            format!(
                "forall {}, {} -> ",
                idx.binder(),
                idx.gallina_pred(idx.binder())
            )
        })
        .collect::<String>();
    let args = hist
        .indices()
        .iter()
        .map(|idx| idx.binder())
        .collect::<Vec<_>>()
        .join(" ");
    if args.is_empty() {
        format!("(forall y, {h} st2 y <-> {h} st y)")
    } else {
        format!("({binds}forall y, {h} st2 {args} y <-> {h} st {args} y)")
    }
}

pub(super) fn build_take_renames(
    schema: &ClusterSchema,
    hist: &HistoryField,
    c_var: Option<&str>,
    target_state: &str,
    target_result: &str,
) -> BTreeMap<String, String> {
    let mut renames = BTreeMap::new();
    if let Some(cv) = c_var {
        let _c = renames.insert(cv.to_owned(), "C".to_owned());
    }
    let _p = renames.insert(schema.take_proc_var().to_owned(), "p".to_owned());
    let _e = renames.insert(schema.take_event_var().to_owned(), "e".to_owned());
    let _s = renames.insert(schema.take_state_var().to_owned(), target_state.to_owned());
    let _r = renames.insert(
        schema.take_result_var().to_owned(),
        target_result.to_owned(),
    );
    for (tb, idx) in hist.take_binders().iter().zip(hist.indices()) {
        let _i = renames.insert(tb.clone(), idx.binder().to_owned());
    }
    if let Some(eb) = hist.elem_binder() {
        let _x = renames.insert(eb.to_owned(), "x".to_owned());
    }
    renames
}

fn history_still_conjunct(
    hist: &HistoryField,
    schema: &ClusterSchema,
    c_var: Option<&str>,
) -> String {
    let renames = build_take_renames(schema, hist, c_var, "st", "r");
    let rhs = render_gallina(hist.take_rhs(), &renames);
    let h = hist.name();
    let idx_binds = hist
        .indices()
        .iter()
        .map(|idx| {
            format!(
                "forall {}, {} -> ",
                idx.binder(),
                idx.gallina_pred(idx.binder())
            )
        })
        .collect::<String>();
    let idx_args = hist
        .indices()
        .iter()
        .map(|idx| idx.binder())
        .collect::<Vec<_>>()
        .join(" ");
    if !hist.is_set() {
        if idx_args.is_empty() {
            return format!("{rhs} = {h} st");
        }
        return format!("({idx_binds}{rhs} = {h} st {idx_args})");
    }
    if idx_args.is_empty() {
        format!("(forall x, {rhs} <-> {h} st x)")
    } else {
        format!("({idx_binds}forall x, {rhs} <-> {h} st {idx_args} x)")
    }
}

pub(super) fn find_take_constants_var(cluster: &PrintedCluster) -> Option<String> {
    let Some(PrintedDef::Definition { body, .. }) = cluster.spec_defs().get("Take") else {
        return None;
    };
    if let AstTerm::Fun { binders, .. } = body {
        return binders.first().map(|b| b.name().to_owned());
    }
    None
}

fn event_domain_arms(shape: &CoreShape, domains: &CoreDomains) -> String {
    let mut arms = Vec::new();
    for v in shape.event().variants() {
        let name = v.name();
        let args = domains.event_args(name).unwrap_or(&[]);
        let vars: Vec<String> = (0..args.len()).map(|i| format!("a{i}")).collect();
        let pat = if vars.is_empty() {
            name.to_owned()
        } else {
            format!("{name} {}", vars.join(" "))
        };
        let body = if let Some(msg_ctor) =
            super::super::lemmas_emit::helpers::arrival_message_for(shape, name)
        {
            let m = if vars.is_empty() {
                msg_ctor.to_owned()
            } else {
                format!("({msg_ctor} {})", vars.join(" "))
            };
            format!("MessageOK {m}")
        } else {
            format!("LocalEventOK ({pat})")
        };
        arms.push(format!("| {pat} => {body}"));
    }
    arms.join("\n  ")
}

fn collect_skip_fields(
    shape: &CoreShape,
    domains: &CoreDomains,
    cluster: Option<&PrintedCluster>,
) -> BTreeSet<String> {
    let mut skip = BTreeSet::new();
    for f in shape.constants().fields() {
        let _i = skip.insert(f.name().to_owned());
    }
    for fs in domains.all_records().values() {
        for (f, _) in fs {
            let _i = skip.insert(f.clone());
        }
    }
    if let Some(cl) = cluster {
        for (_, def) in cl.spec_defs().iter() {
            if let PrintedDef::Record(rec) = def {
                for f in rec.fields() {
                    let _i = skip.insert(f.name().to_owned());
                }
            }
        }
    }
    let _n = skip.insert("node".to_owned());
    let _o = skip.insert("out".to_owned());
    skip
}

fn collect_spec_unfolds(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Vec<String> {
    let skip = collect_skip_fields(shape, domains, None);
    let mut order = vec!["Step".to_owned(), "InitNode".to_owned()];
    let mut seen: BTreeSet<String> = order.iter().cloned().collect();
    collect_defs_from(
        spec,
        shape.step_body(),
        false,
        true,
        &skip,
        &mut seen,
        &mut order,
    );
    collect_defs_from(
        spec,
        shape.init_body(),
        false,
        true,
        &skip,
        &mut seen,
        &mut order,
    );
    order
}

fn collect_domain_unfolds(
    spec: &PrintedSpec,
    shape: &CoreShape,
    domains: &CoreDomains,
) -> Vec<String> {
    let skip = collect_skip_fields(shape, domains, None);
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    for root in [
        "NodeOK",
        "EventOK",
        "LocalEventOK",
        "MessageOK",
        "of_message",
        "Assumptions",
    ]
    .into_iter()
    .chain(
        spec.iter()
            .filter_map(|(n, _)| n.ends_with("OK").then_some(n)),
    ) {
        if let Some(PrintedDef::Definition { body, .. }) = spec.get(root) {
            if seen.insert(root.to_owned()) {
                order.push(root.to_owned());
            }
            collect_defs_from(spec, body, true, false, &skip, &mut seen, &mut order);
        }
    }
    order
}

fn collect_hist_unfolds(
    spec: &PrintedSpec,
    cluster: &PrintedCluster,
    shape: &CoreShape,
    domains: &CoreDomains,
    schema: &ClusterSchema,
) -> Vec<String> {
    let skip = collect_skip_fields(shape, domains, Some(cluster));
    let mut order = vec!["NodeEq".to_owned()];
    let mut seen: BTreeSet<String> = order.iter().cloned().collect();
    for banned in ["Step", "InitNode", "upd"] {
        let _b = seen.insert(banned.to_owned());
    }
    for hist in schema.histories() {
        collect_defs_from(
            cluster.spec_defs(),
            hist.take_rhs(),
            false,
            true,
            &skip,
            &mut seen,
            &mut order,
        );
        collect_defs_from(
            spec,
            hist.take_rhs(),
            false,
            true,
            &skip,
            &mut seen,
            &mut order,
        );
    }
    order
}

pub(super) fn collect_defs_from(
    defs: &PrintedSpec,
    term: &AstTerm,
    include_prop: bool,
    skip_eqb: bool,
    skip: &BTreeSet<String>,
    seen: &mut BTreeSet<String>,
    order: &mut Vec<String>,
) {
    let mut idents = Vec::new();
    term.collect_idents(&mut idents);
    for id in idents {
        let Some(short) = id.strip_prefix(SPEC_PREFIX) else {
            continue;
        };
        if skip.contains(short) || seen.contains(short) || (skip_eqb && short.ends_with("_eqb")) {
            continue;
        }
        let Some(PrintedDef::Definition { body, ty, .. }) = defs.get(short) else {
            continue;
        };
        if !include_prop && is_prop_ty(ty) {
            continue;
        }
        let _i = seen.insert(short.to_owned());
        order.push(short.to_owned());
        collect_defs_from(defs, body, include_prop, skip_eqb, skip, seen, order);
    }
}

fn is_prop_ty(ty: &AstTerm) -> bool {
    let mut cur = ty;
    while let AstTerm::Forall { body, .. } = cur {
        cur = body;
    }
    matches!(cur, AstTerm::Sort(s) if s == "Prop")
}

pub(super) fn ensure_valid_history_count(schema: &ClusterSchema) -> Result<(), RustGenError> {
    if schema.histories().is_empty() {
        return Err(RustGenError::at(
            "State",
            "`search covering` requires at least one history variable",
        ));
    }
    Ok(())
}
