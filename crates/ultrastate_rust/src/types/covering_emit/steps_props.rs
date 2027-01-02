// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Take.v`, `Next.v`, `Still.v`, and `Covered_<Property>.v`.

use std::collections::BTreeSet;

use super::gallina_print::render_gallina;
use super::names_covers::{build_take_renames, collect_defs_from, find_take_constants_var};
use super::HEADER;
use crate::{
    ClusterProperty, ClusterSchema, CoreDomains, HistoryField, PrintedCluster, PrintedDef,
    StillMode,
};

pub(super) fn emit_take_v(schema: &ClusterSchema, cluster: &PrintedCluster) -> String {
    let c_var = find_take_constants_var(cluster);
    let net = schema.net_field();
    let nodes = schema.nodes_field();
    let mut h_names = vec![nodes.to_owned(), net.to_owned()];
    let mut next_hists = Vec::with_capacity(schema.histories().len());
    for hist in schema.histories() {
        h_names.push(hist.name().to_owned());
        next_hists.push(witness_history_expr(hist, schema, c_var.as_deref()));
    }
    let state_ctor = match cluster.spec_defs().get("State") {
        Some(PrintedDef::Record(r)) => r.constructor(),
        _ => "mkState",
    };
    let member_p = schema.member_gallina("p");
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraStep Require Import Step.\n\
         From UltraCluster Require Import Equal Covering.\n\
         From Proof Require Import Spec Names Covers Order NodeEq.\n\
         Open Scope Z_scope.\n\n\
         Lemma Take_covers : forall {{C : Constants}} st st2 st' p e,\n  \
           Assumptions -> (forall m : Message, {net} st2 m \\/ ~ {net} st2 m) ->\n  \
           StateOK st2 -> Still st2 -> Covers st2 st ->\n  \
           {member_p} -> Offered st2 p e -> Take p e st st' ->\n  \
           (exists st2', Take p e st2 st2' /\\ Covers st2' st') \\/ Covers st2 st'.\n\
         Proof.\n  \
           intro C.\n  \
           take_covers_script (@Step_NodeEq C) (@NodeEq_dec C) (@NodeEq_sym C) (@NodeEq_trans C)\n    \
             ltac:(unfold Take, Covers; cbn [{}])\n    \
             unfold_hist\n    \
             ltac:(eexists ({state_ctor} (upd ({nodes} st2) p (node r2)) (fun m => {net} st2 m \\/ In m (out r2)) {})).\n\
         Qed.\n",
        h_names.join(" "),
        next_hists.join(" ")
    )
}

fn witness_history_expr(
    hist: &HistoryField,
    schema: &ClusterSchema,
    c_var: Option<&str>,
) -> String {
    let renames = build_take_renames(schema, hist, c_var, "st2", "r2");
    let rhs = render_gallina(hist.take_rhs(), &renames);
    let idx_binds = hist
        .indices()
        .iter()
        .map(|i| i.binder())
        .collect::<Vec<_>>()
        .join(" ");
    if !hist.is_set() {
        if idx_binds.is_empty() {
            return format!("({rhs})");
        }
        return format!("(fun {idx_binds} => {rhs})");
    }
    if idx_binds.is_empty() {
        format!("(fun x => {rhs})")
    } else {
        format!("(fun {idx_binds} x => {rhs})")
    }
}

pub(super) fn emit_next_v(schema: &ClusterSchema) -> String {
    let net = schema.net_field();
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.\n\
         From UltraCluster Require Import Covering.\n\
         From Proof Require Import Spec Covers Take.\n\
         Open Scope Z_scope.\n\n\
         Lemma Next_covers : forall {{C : Constants}} st st2 st',\n  \
           Assumptions -> (forall m : Message, {net} st2 m \\/ ~ {net} st2 m) ->\n  \
           StateOK st2 -> Still st2 -> Covers st2 st -> Next st st' ->\n  \
           (exists st2', Next st2 st2' /\\ Covers st2' st') \\/ Covers st2 st'.\n\
         Proof.\n  \
           intro C. next_covers_script (@Take_covers C).\n\
         Qed.\n"
    )
}

pub(super) fn emit_still_v(schema: &ClusterSchema, still_mode: &StillMode) -> String {
    match still_mode {
        StillMode::Proved => format!(
            "{HEADER}\
             From Stdlib Require Import ZArith Lia List Bool.\n\
             From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
             From UltraStep Require Import Step.\n\
             From UltraCluster Require Import Equal Covering.\n\
             From Proof Require Import Spec Names Covers.\n\
             Open Scope Z_scope.\n\n\
             Lemma Still_all : forall {{C : Constants}} st, StateOK st -> Still st.\n\
             Proof.\n  \
               intros C st. unfold Still. still_script unfold_hist.\n\
             Qed.\n"
        ),
        StillMode::Computed => {
            let nodes = schema.nodes_field();
            let net = schema.net_field();
            let nodes_x = schema.nodes_x_field();
            let net_x = schema.net_x_field();
            let mut cbn_den = vec![nodes.to_owned(), net.to_owned()];
            let mut cbn_x = vec![nodes_x.to_owned(), net_x.to_owned()];
            for h in schema.histories() {
                cbn_den.push(h.name().to_owned());
                cbn_x.push(h.x_name().to_owned());
            }
            cbn_den.push("den".to_owned());
            format!(
                "{HEADER}\
                 From Stdlib Require Import ZArith List Bool.\n\
                 From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
                 From Proof Require Import Spec Exec Covers.\n\
                 Open Scope Z_scope.\n\n\
                 Lemma Still_computed : forall {{C : Constants}} sx, stillX sx = true -> Still (den sx).\n\
                 Proof.\n  \
                   intros C sx Hstill p e Hp Ho r Hnode Hnet.\n  \
                   unfold Offered in Ho. cbn [{net} den] in Ho.\n  \
                   pose proof (stillX_ok sx Hstill p e Hp Ho Hnode Hnet) as Hok.\n  \
                   cbn [{}] in *. cbn [{}] in Hok.\n  \
                   repeat match goal with H : _ /\\ _ |- _ => destruct H end.\n  \
                   conjuncts; intros;\n    \
                     first [ apply iff_sym; eauto\n          \
                           | symmetry; eauto\n          \
                           | match goal with H : _ |- _ => apply iff_sym; exact H end\n          \
                           | match goal with H : _ |- _ => symmetry; exact H end ].\n\
                 Qed.\n",
                cbn_den.join(" "),
                cbn_x.join(" ")
            )
        }
        StillMode::Invariant(name) => format!(
            "{HEADER}\
             (* refused: `still invariant {name}` is not supported by covering search. *)\n"
        ),
    }
}

pub(super) fn emit_covered_v(
    prop: &ClusterProperty,
    cluster: &PrintedCluster,
    shape: &crate::CoreShape,
    domains: &CoreDomains,
) -> String {
    let pname = prop.name();
    if prop.has_exists_over_set_history() {
        return format!(
            "{HEADER}\
             From Stdlib Require Import ZArith List Bool.\n\
             From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.\n\
             From Proof Require Import Spec Covers.\n\
             Open Scope Z_scope.\n\n\
             Lemma {pname}_covered : forall {{C : Constants}} st st2,\n  \
               Covers st2 st -> {pname} st2 -> {pname} st.\n\
             Proof.\n  \
               fail \"prove `{pname}_covered` in rocq/cluster/hand/Covered_{pname}.v\".\n\
             Qed.\n"
        );
    }
    let mut skip = BTreeSet::new();
    for f in shape.constants().fields() {
        let _i = skip.insert(f.name().to_owned());
    }
    for fs in domains.all_records().values() {
        for (f, _) in fs {
            let _i = skip.insert(f.clone());
        }
    }
    if let Some(PrintedDef::Record(rec)) = cluster.spec_defs().get("State") {
        for f in rec.fields() {
            let _i = skip.insert(f.name().to_owned());
        }
    }
    let mut unfolds = vec![pname.to_owned()];
    let mut seen: BTreeSet<String> = unfolds.iter().cloned().collect();
    if let Some(PrintedDef::Definition { body, .. }) = cluster.spec_defs().get(pname) {
        collect_defs_from(
            cluster.spec_defs(),
            body,
            true,
            true,
            &skip,
            &mut seen,
            &mut unfolds,
        );
    }
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraCluster Require Import Covering.\n\
         From Proof Require Import Spec Covers.\n\
         Open Scope Z_scope.\n\n\
         Lemma {pname}_covered : forall {{C : Constants}} st st2,\n  \
           Covers st2 st -> {pname} st2 -> {pname} st.\n\
         Proof.\n  \
           intros C st st2 [Hn [Hm Hh]] H.\n  \
           unfold {} in *.\n  \
           covered_script Hn ltac:(unfold NodeEq in *).\n\
         Qed.\n",
        unfolds.join(", ")
    )
}
