// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Gate-owned Rocq probes for `ClusterGate` (`--covering` and `--states`).
//!
//! Every probe defines its trusted statement terms from `Proof.Spec` / `Proof.Exec` before
//! loading any untrusted generated module (always without `Import`), and ends with
//! `Print Assumptions proved.`.

use super::printed_cluster::{PrintedClusterInfo, PrintedHistory};

const PRINT_ASSUMPTIONS: &str = "\
Set Printing Fully Qualified.\n\
Set Printing Width 100000.\n\
Set Printing Depth 100000.\n\
Print Assumptions proved.\n";

fn gate_defs(info: &PrintedClusterInfo) -> String {
    let nodes = info.nodes_field();
    let net = info.net_field();
    let member_q = info.member_pred();
    let mut covers_parts = vec![
        format!("(forall q : Corelib.Numbers.BinNums.Z, {member_q} -> Proof.Spec.NodeEq (Proof.Spec.{nodes} st2 q) (Proof.Spec.{nodes} st q))"),
        format!("(forall m : Proof.Spec.Message, Proof.Spec.{net} st m -> Proof.Spec.{net} st2 m)"),
    ];
    for hist in info.histories() {
        covers_parts.push(history_conjunct(hist, "st2", "st"));
    }
    format!(
        "Definition gate_Covers {{C : Proof.Spec.Constants}} (st2 st : Proof.Spec.State) : Prop :=\n  {}.\n\
         Definition gate_StateOK {{C : Proof.Spec.Constants}} (st : Proof.Spec.State) : Prop :=\n  \
           (forall q : Corelib.Numbers.BinNums.Z, {member_q} -> Proof.Spec.NodeOK (Proof.Spec.{nodes} st q)) /\\\n  \
           (forall m : Proof.Spec.Message, Proof.Spec.{net} st m -> Proof.Spec.MessageOK m).\n",
        covers_parts.join(" /\\\n  ")
    )
}

fn gate_same_def(info: &PrintedClusterInfo) -> String {
    let nodes = info.nodes_field();
    let net = info.net_field();
    let member_q = info.member_pred();
    let mut parts = vec![
        format!("(forall q : Corelib.Numbers.BinNums.Z, {member_q} -> Proof.Spec.NodeEq (Proof.Spec.{nodes} a q) (Proof.Spec.{nodes} b q))"),
        format!("(forall m : Proof.Spec.Message, Proof.Spec.{net} a m <-> Proof.Spec.{net} b m)"),
    ];
    for hist in info.histories() {
        parts.push(history_conjunct(hist, "a", "b"));
    }
    format!(
        "Definition gate_Same {{C : Proof.Spec.Constants}} (a b : Proof.Spec.State) : Prop :=\n  {}.\n",
        parts.join(" /\\\n  ")
    )
}

fn history_conjunct(hist: &PrintedHistory, lhs: &str, rhs: &str) -> String {
    let name = hist.name();
    let binds: String = hist
        .indices()
        .iter()
        .map(|(var, dom)| format!("forall {var} : Corelib.Numbers.BinNums.Z, {dom} -> "))
        .collect();
    let args = if hist.indices().is_empty() {
        String::new()
    } else {
        let joined = hist
            .indices()
            .iter()
            .map(|(var, _)| var.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        format!(" {joined}")
    };
    if hist.is_set() {
        format!(
            "({binds}forall y, Proof.Spec.{name} {lhs}{args} y <-> Proof.Spec.{name} {rhs}{args} y)"
        )
    } else if binds.is_empty() {
        format!("Proof.Spec.{name} {lhs} = Proof.Spec.{name} {rhs}")
    } else {
        format!("({binds}Proof.Spec.{name} {lhs}{args} = Proof.Spec.{name} {rhs}{args})")
    }
}

fn covering_header(info: &PrintedClusterInfo) -> String {
    format!(
        "From Stdlib Require Import ZArith List.\n\
         From UltraState Require Import Majority.\n\
         From Proof Require Spec.\n\
         Open Scope Z_scope.\n\
         {}\n",
        gate_defs(info)
    )
}

/// Probe pinning `Proof.Covers.{Covers, StateOK}` to gate definitions by `reflexivity`.
pub(crate) fn probe_covers(info: &PrintedClusterInfo) -> String {
    format!(
        "{}\
         From Proof Require Covers.\n\
         Lemma proved :\n  \
           (forall (C : Proof.Spec.Constants) st2 st, @gate_Covers C st2 st = @Proof.Covers.Covers C st2 st) /\\\n  \
           (forall (C : Proof.Spec.Constants) st, @gate_StateOK C st = @Proof.Covers.StateOK C st).\n\
         Proof. split; intros; reflexivity. Qed.\n\
         {PRINT_ASSUMPTIONS}",
        covering_header(info)
    )
}

/// Probe verifying `Proof.Order.Covers_refl` against `gate_Covers`.
pub(crate) fn probe_covers_refl(info: &PrintedClusterInfo) -> String {
    format!(
        "{}\
         Definition stated : Prop := forall (C : Proof.Spec.Constants) st, @gate_Covers C st st.\n\
         From Proof Require Order.\n\
         Definition proved : stated := @Proof.Order.Covers_refl.\n\
         {PRINT_ASSUMPTIONS}",
        covering_header(info)
    )
}

/// Probe verifying `Proof.Order.Covers_trans` against `gate_Covers`.
pub(crate) fn probe_covers_trans(info: &PrintedClusterInfo) -> String {
    format!(
        "{}\
         Definition stated : Prop :=\n  \
           forall (C : Proof.Spec.Constants) a b c, @gate_Covers C a b -> @gate_Covers C b c -> @gate_Covers C a c.\n\
         From Proof Require Order.\n\
         Definition proved : stated := @Proof.Order.Covers_trans.\n\
         {PRINT_ASSUMPTIONS}",
        covering_header(info)
    )
}

/// Probe verifying `Proof.Next.Next_covers` against `gate_Covers`, `gate_StateOK`, and `Covers.Still`.
pub(crate) fn probe_next_covers(info: &PrintedClusterInfo) -> String {
    let net = info.net_field();
    format!(
        "{}\
         From Proof Require Covers.\n\
         Definition stated : Prop :=\n  \
           forall (C : Proof.Spec.Constants) st st2 st',\n    \
             @Proof.Spec.Assumptions C ->\n    \
             (forall m : Proof.Spec.Message, Proof.Spec.{net} st2 m \\/ ~ Proof.Spec.{net} st2 m) ->\n    \
             @gate_StateOK C st2 -> @Proof.Covers.Still C st2 -> @gate_Covers C st2 st ->\n    \
             @Proof.Spec.Next C st st' ->\n    \
             (exists st2', @Proof.Spec.Next C st2 st2' /\\ @gate_Covers C st2' st') \\/ @gate_Covers C st2 st'.\n\
         From Proof Require Next.\n\
         Definition proved : stated := @Proof.Next.Next_covers.\n\
         {PRINT_ASSUMPTIONS}",
        covering_header(info)
    )
}

fn still_den_helpers(info: &PrintedClusterInfo) -> String {
    let net_x = info.net_x_field();
    format!(
        "Lemma gate_state_ok_den : forall (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX),\n  \
           @Proof.Exec.StateXOK C sx -> @gate_StateOK C (Proof.Exec.den sx).\n\
         Proof.\n  \
           intros C sx H. unfold Proof.Exec.StateXOK in H. unfold gate_StateOK.\n  \
           split; [exact (proj1 H) | exact (proj1 (proj2 H))].\n\
         Qed.\n\
         Lemma gate_net_dec_den : forall (C : Proof.Spec.Constants) (sx : Proof.Exec.StateX) (m : Proof.Spec.Message),\n  \
           Proof.Spec.{} (Proof.Exec.den sx) m \\/ ~ Proof.Spec.{} (Proof.Exec.den sx) m.\n\
         Proof.\n  \
           intros C sx m. exact (UltraCluster.Equal.in_list_dec Proof.Exec.Message_eqb Proof.Exec.Message_eqb_ok (Proof.Exec.{net_x} sx) m).\n\
         Qed.\n",
        info.net_field(),
        info.net_field()
    )
}

/// Probe verifying `still proved` (`Still_all` + `Next_covers`) without mentioning `Covers.Still`.
pub(crate) fn probe_still_proved(info: &PrintedClusterInfo) -> String {
    let net = info.net_field();
    format!(
        "From Stdlib Require Import ZArith List.\n\
         From UltraState Require Import Majority.\n\
         From UltraCluster Require Import Equal.\n\
         From Proof Require Spec Exec.\n\
         Open Scope Z_scope.\n\
         {}\n\
         {}\n\
         Definition stated_state : Prop :=\n  \
           forall (C : Proof.Spec.Constants) st st2 st',\n    \
             @Proof.Spec.Assumptions C ->\n    \
             (forall m : Proof.Spec.Message, Proof.Spec.{net} st2 m \\/ ~ Proof.Spec.{net} st2 m) ->\n    \
             @gate_StateOK C st2 -> @gate_Covers C st2 st -> @Proof.Spec.Next C st st' ->\n    \
             (exists st2', @Proof.Spec.Next C st2 st2' /\\ @gate_Covers C st2' st') \\/ @gate_Covers C st2 st'.\n\
         Definition stated_exec : Prop :=\n  \
           forall (C : Proof.Spec.Constants) st sx2 st',\n    \
             @Proof.Spec.Assumptions C -> @Proof.Exec.StateXOK C sx2 ->\n    \
             @gate_Covers C (Proof.Exec.den sx2) st -> @Proof.Spec.Next C st st' ->\n    \
             (exists st2', @Proof.Spec.Next C (Proof.Exec.den sx2) st2' /\\ @gate_Covers C st2' st') \\/\n    \
             @gate_Covers C (Proof.Exec.den sx2) st'.\n\
         From Proof Require Next Still.\n\
         Lemma proved : stated_state /\\ stated_exec.\n\
         Proof.\n  \
           split.\n  \
           - intros C st st2 st' HA Hdec Hok Hc Hn.\n    \
             exact (@Proof.Next.Next_covers C st st2 st' HA Hdec Hok (@Proof.Still.Still_all C st2 Hok) Hc Hn).\n  \
           - intros C st sx2 st' HA Hxok Hc Hn.\n    \
             pose proof (gate_state_ok_den C sx2 Hxok) as Hok.\n    \
             exact (@Proof.Next.Next_covers C st (Proof.Exec.den sx2) st' HA (gate_net_dec_den C sx2) Hok (@Proof.Still.Still_all C _ Hok) Hc Hn).\n\
         Qed.\n\
         {PRINT_ASSUMPTIONS}",
        gate_defs(info),
        still_den_helpers(info)
    )
}

/// Probe verifying `still computed` (`Still_computed` + `Next_covers`) without mentioning `Covers.Still`.
pub(crate) fn probe_still_computed(info: &PrintedClusterInfo) -> String {
    format!(
        "From Stdlib Require Import ZArith List.\n\
         From UltraState Require Import Majority.\n\
         From UltraCluster Require Import Equal.\n\
         From Proof Require Spec Exec.\n\
         Open Scope Z_scope.\n\
         {}\n\
         {}\n\
         Definition stated : Prop :=\n  \
           forall (C : Proof.Spec.Constants) st sx2 st',\n    \
             @Proof.Spec.Assumptions C -> @Proof.Exec.StateXOK C sx2 ->\n    \
             @Proof.Exec.stillX C sx2 = Corelib.Init.Datatypes.true ->\n    \
             @gate_Covers C (Proof.Exec.den sx2) st -> @Proof.Spec.Next C st st' ->\n    \
             (exists st2', @Proof.Spec.Next C (Proof.Exec.den sx2) st2' /\\ @gate_Covers C st2' st') \\/\n    \
             @gate_Covers C (Proof.Exec.den sx2) st'.\n\
         From Proof Require Next Still.\n\
         Lemma proved : stated.\n\
         Proof.\n  \
           intros C st sx2 st' HA Hxok Hstill Hc Hn.\n  \
           exact (@Proof.Next.Next_covers C st (Proof.Exec.den sx2) st' HA (gate_net_dec_den C sx2)\n    \
             (gate_state_ok_den C sx2 Hxok) (@Proof.Still.Still_computed C sx2 Hstill) Hc Hn).\n\
         Qed.\n\
         {PRINT_ASSUMPTIONS}",
        gate_defs(info),
        still_den_helpers(info)
    )
}

/// Probe verifying `Proof.Covered_<prop>.<prop>_covered` against `gate_Covers`.
pub(crate) fn probe_covered(info: &PrintedClusterInfo, prop: &str) -> String {
    format!(
        "{}\
         Definition stated : Prop :=\n  \
           forall (C : Proof.Spec.Constants) st st2, @gate_Covers C st2 st -> @Proof.Spec.{prop} C st2 -> @Proof.Spec.{prop} C st.\n\
         From Proof Require Covered_{prop}.\n\
         Definition proved : stated := @Proof.Covered_{prop}.{prop}_covered.\n\
         {PRINT_ASSUMPTIONS}",
        covering_header(info)
    )
}

/// Probe verifying `Text.v` matches `core.txt`'s `instance`, `proof.txt` property order,
/// `stillX` (when `still computed`), `state_rel'` / `state_same'_ok`, and zero-axiom
/// `agree_means` / `inside_ok` / `agree_inside`. Loads `Text` without `Import` to prevent shadowing.
pub(crate) fn probe_text(
    info: &PrintedClusterInfo,
    instance: &str,
    decided_props: &[String],
    still_computed: bool,
) -> String {
    let still_fn = if still_computed {
        "Proof.Exec.stillX"
    } else {
        "fun _ => Corelib.Init.Datatypes.true"
    };
    let mut truths = "UltraCluster.Compare.Told".to_owned();
    for p in decided_props.iter().rev() {
        truths = format!("(UltraCluster.Compare.Truth (Proof.Exec.{p}X x) {truths})");
    }
    let same_def = gate_same_def(info);
    format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Majority Finite.\n\
         From UltraCluster Require Import Compare.\n\
         From Proof Require Import Spec Exec.\n\
         Open Scope Z_scope.\n\
         #[local] Instance sizes_of_core : Proof.Spec.Constants := ({instance}).\n\
         Definition gate_nextX := Proof.Exec.nextX.\n\
         Definition gate_StateXOK := Proof.Exec.StateXOK.\n\
         Definition gate_still : Proof.Exec.StateX -> Corelib.Init.Datatypes.bool := {still_fn}.\n\
         Definition gate_truths (x : Proof.Exec.StateX) : UltraCluster.Compare.Truths := {truths}.\n\
         {same_def}\
         From Proof Require Text.\n\
         Definition compared :=\n  \
           UltraCluster.Compare.compare Proof.Text.read' Proof.Text.inside' Proof.Text.state_same'\n    \
             gate_nextX Proof.Text.after' gate_still gate_truths.\n\
         Lemma proved_compare :\n  \
           Corelib.Init.Logic.eq Proof.Text.sizes' sizes_of_core /\\\n  \
           Corelib.Init.Logic.eq Proof.Text.compare' compared.\n\
         Proof. split; reflexivity. Qed.\n\
         Lemma proved_agree_means : forall ls n s,\n  \
           Corelib.Init.Logic.eq (Proof.Text.compare' ls) (UltraCluster.Compare.Agree n s) ->\n  \
           Corelib.Init.Logic.eq n (Stdlib.ZArith.BinInt.Z.of_nat (Corelib.Init.Datatypes.length (Stdlib.Lists.List.flat_map (@UltraCluster.Compare.listed _ _) ls))) /\\\n  \
           Corelib.Init.Logic.eq s (@UltraCluster.Compare.steps _ _ _ Proof.Text.read' gate_nextX (Stdlib.Lists.List.flat_map (@UltraCluster.Compare.listed _ _) ls)) /\\\n  \
           Stdlib.Lists.List.Forall (@UltraCluster.Compare.Agrees _ _ _ Proof.Text.read' Proof.Text.inside' gate_nextX Proof.Text.after' gate_still gate_truths Proof.Text.state_rel') (Stdlib.Lists.List.flat_map (@UltraCluster.Compare.listed _ _) ls).\n\
         Proof. exact Proof.Text.agree_means. Qed.\n\
         Lemma proved_state_rel : forall a b,\n  \
           Proof.Text.state_rel' a b -> @gate_Same sizes_of_core (Proof.Exec.den a) (Proof.Exec.den b).\n\
         Proof.\n  \
           intros a b H. unfold Proof.Text.state_rel' in H. unfold gate_Same.\n  \
           cbn in *. unfold UltraState.Majority.Member in *. cbn in *.\n  \
           repeat match goal with K : _ /\\ _ |- _ => destruct K end.\n  \
           repeat match goal with |- _ /\\ _ => split end; intros;\n  \
           first [ eauto | match goal with K : _ |- _ => apply K; lia end ].\n\
         Qed.\n\
         Lemma proved_state_same : forall a b,\n  \
           Corelib.Init.Logic.eq (Proof.Text.state_same' a b) Corelib.Init.Datatypes.true ->\n  \
           @gate_Same sizes_of_core (Proof.Exec.den a) (Proof.Exec.den b).\n\
         Proof. intros a b H. exact (proved_state_rel a b (Proof.Text.state_same'_ok a b H)). Qed.\n\
         Lemma proved_inside_ok : forall w,\n  \
           UltraState.Finite.decides (gate_StateXOK (Proof.Text.read' w)) (Proof.Text.inside' w).\n\
         Proof. exact Proof.Text.inside_ok. Qed.\n\
         Lemma proved_agree_inside : forall ls n s,\n  \
           Corelib.Init.Logic.eq (Proof.Text.compare' ls) (UltraCluster.Compare.Agree n s) ->\n  \
           Stdlib.Lists.List.Forall (fun c => let '(w, _, _) := c in gate_StateXOK (Proof.Text.read' w))\n    \
             (Stdlib.Lists.List.flat_map (@UltraCluster.Compare.listed _ _) ls).\n\
         Proof. exact Proof.Text.agree_inside. Qed.\n\
         Definition proved := (proved_compare, proved_agree_means, proved_state_rel, proved_state_same, proved_inside_ok, proved_agree_inside).\n\
         {PRINT_ASSUMPTIONS}"
    )
}

/// Probe verifying `Start.v`'s `init_agrees` against `Text` and `Exec.initX`.
/// Loads `Text` and `Start` without `Import` to prevent shadowing.
pub(crate) fn probe_start(instance: &str) -> String {
    format!(
        "From Stdlib Require Import ZArith Bool.\n\
         From Proof Require Import Spec Exec.\n\
         Open Scope Z_scope.\n\
         #[local] Instance sizes_of_core : Proof.Spec.Constants := ({instance}).\n\
         Definition gate_initX := Proof.Exec.initX.\n\
         From Proof Require Text Start.\n\
         Lemma proved :\n  \
           Corelib.Init.Logic.eq\n    \
             (Corelib.Init.Datatypes.andb (Proof.Text.inside' Proof.Start.init')\n      \
               (Proof.Text.state_same' (Proof.Text.read' Proof.Start.init') gate_initX))\n    \
             Corelib.Init.Datatypes.true.\n\
         Proof. exact Proof.Start.init_agrees. Qed.\n\
         {PRINT_ASSUMPTIONS}"
    )
}

/// Probe verifying `States_<k>.v`'s `states_agree` with exact counts parsed from file text.
/// Loads `Text` and `States_<k>` without `Import` to prevent shadowing.
pub(crate) fn probe_states_file(instance: &str, index: u64, states: u64, steps: u64) -> String {
    format!(
        "From Stdlib Require Import ZArith.\n\
         From UltraCluster Require Import Compare.\n\
         From Proof Require Import Spec Exec.\n\
         Open Scope Z_scope.\n\
         #[local] Instance sizes_of_core : Proof.Spec.Constants := ({instance}).\n\
         From Proof Require Text States_{index}.\n\
         Lemma proved :\n  \
           Corelib.Init.Logic.eq (Proof.Text.compare' Proof.States_{index}.cases')\n    \
             (UltraCluster.Compare.Agree {states} {steps}).\n\
         Proof. exact Proof.States_{index}.states_agree. Qed.\n\
         {PRINT_ASSUMPTIONS}"
    )
}
