// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Emits `Order.v`, per-arm `NodeEq_<Arm>.v`, and combined `NodeEq.v`.

use super::super::lemmas_emit::helpers::{arrival_message_for, rocq_raw_type};
use super::HEADER;
use crate::{CoreDomains, CoreShape};

pub(super) fn emit_order_v() -> String {
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraStep Require Import Step.\n\
         From UltraCluster Require Import Equal Covering.\n\
         From Proof Require Import Spec Exec Covers.\n\
         Open Scope Z_scope.\n\n\
         Lemma NodeEq_refl : forall {{C : Constants}} (a : Node), NodeEq a a.\n\
         Proof. unfold NodeEq. eq_refl_script. Qed.\n\n\
         Lemma NodeEq_sym : forall {{C : Constants}} (a b : Node), NodeEq a b -> NodeEq b a.\n\
         Proof. unfold NodeEq. eq_sym_script. Qed.\n\n\
         Lemma NodeEq_trans : forall {{C : Constants}} (a b c : Node), NodeEq a b -> NodeEq b c -> NodeEq a c.\n\
         Proof. unfold NodeEq. eq_trans_script. Qed.\n\n\
         Lemma NodeEq_dec : forall {{C : Constants}} (a b : Node), NodeEq a b \\/ ~ NodeEq a b.\n\
         Proof. intros C a b. exact (decides_dec _ _ (NodeEq_ok a b)). Qed.\n\n\
         Lemma Covers_refl : forall {{C : Constants}} st, Covers st st.\n\
         Proof. intros C st. unfold Covers. covers_refl_script (@NodeEq_refl C). Qed.\n\n\
         Lemma Covers_trans : forall {{C : Constants}} a b c, Covers a b -> Covers b c -> Covers a c.\n\
         Proof. intros C a b c. unfold Covers. covers_trans_script (@NodeEq_trans C). Qed.\n"
    )
}

pub(super) fn emit_node_eq_arm_v(shape: &CoreShape, domains: &CoreDomains, arm: &str) -> String {
    let ev_args = domains.event_args(arm).unwrap_or(&[]);
    let arg_binders: Vec<String> = ev_args
        .iter()
        .map(|(a, d)| format!("(a_{a} : {})", rocq_raw_type(d)))
        .collect();
    let arg_names: Vec<String> = ev_args.iter().map(|(a, _)| format!("a_{a}")).collect();
    let (ev_expr, ev_hyp) = if let Some(msg_ctor) = arrival_message_for(shape, arm) {
        let m = if arg_names.is_empty() {
            msg_ctor.to_owned()
        } else {
            format!("({msg_ctor} {})", arg_names.join(" "))
        };
        (format!("(of_message {m})"), format!("MessageOK {m}"))
    } else {
        let e = if arg_names.is_empty() {
            arm.to_owned()
        } else {
            format!("({arm} {})", arg_names.join(" "))
        };
        (e.clone(), format!("LocalEventOK {e}"))
    };
    let binders = if arg_binders.is_empty() {
        "{C : Constants} (s t : Node)".to_owned()
    } else {
        format!("{{C : Constants}} (s t : Node) {}", arg_binders.join(" "))
    };
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.\n\
         From UltraStep Require Import Step.\n\
         From UltraCluster Require Import Equal.\n\
         From Proof Require Import Spec Names.\n\
         Open Scope Z_scope.\n\n\
         Lemma Step_NodeEq_{arm} : forall {binders},\n  \
           Assumptions -> NodeOK s -> {ev_hyp} -> NodeEq s t ->\n  \
           NodeEq (node (Step s {ev_expr})) (node (Step t {ev_expr})) /\\ \
           out (Step s {ev_expr}) = out (Step t {ev_expr}).\n\
         Proof.\n  \
           intros. unfold_spec. unfold_domains. unfold NodeEq in *.\n  \
           node_eq_script s t dom_tac.\n\
         Qed.\n"
    )
}

pub(super) fn emit_node_eq_v(shape: &CoreShape) -> String {
    let imports: Vec<String> = shape
        .event()
        .variants()
        .iter()
        .map(|v| format!("NodeEq_{}", v.name()))
        .collect();
    let mut dispatch = Vec::new();
    for v in shape.event().variants() {
        let arm = v.name();
        dispatch.push(format!("apply Step_NodeEq_{arm}; assumption"));
    }
    format!(
        "{HEADER}\
         From Stdlib Require Import ZArith List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster.\n\
         From Proof Require Import Spec Names {}.\n\
         Open Scope Z_scope.\n\n\
         Lemma Step_NodeEq : forall {{C : Constants}} (s t : Node) (e : Event),\n  \
           Assumptions -> NodeOK s -> EventDomain e -> NodeEq s t ->\n  \
           NodeEq (node (Step s e)) (node (Step t e)) /\\ out (Step s e) = out (Step t e).\n\
         Proof.\n  \
           intros C s t e HA Hok He Hne. destruct e; cbn [EventDomain] in He;\n  \
           [ {} ].\n\
         Qed.\n",
        imports.join(" "),
        dispatch.join(" | ")
    )
}
