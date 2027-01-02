// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Gate-owned Rocq probe generators for `CoreGate`.
//!
//! Each probe states the claim using `Proof.Spec.*` (plus `Proof.Names` / `Proof.Cases_<Arm>`
//! only where required by the statement) **before** importing the proof module under test, binds
//! `proved : stated`, and prints axioms with full qualification.

mod clauses;
mod names;

use std::collections::BTreeMap;

use super::plan::{ArmContract, ExtractedLemma, FieldBounds};
use super::printed_core::{CoreVariant, PrintedCoreSpec};
use clauses::{
    agree_clause, cover_diff_clause, cover_eq_clause, cover_event_expr_and_hyp, eq_after_clause,
    event_expr_and_hyp, kept_after_clause, singleton_lemma,
};
pub(crate) use names::probe_names;

pub(super) fn print_assumptions() -> &'static str {
    "Set Printing Fully Qualified.\n\
     Set Printing Width 100000.\n\
     Set Printing Depth 100000.\n\
     Print Assumptions proved.\n"
}

/// Probe proving `@Proof.Spec.Assumptions _gate_inst` directly in Rocq.
pub(crate) fn probe_assumptions(spec: &PrintedCoreSpec, instance: &str) -> String {
    let unfolds = if spec.assumptions_unfolds().is_empty() {
        String::new()
    } else {
        format!(", {}", spec.assumptions_unfolds().join(", "))
    };
    let mut text = format!(
        "From Stdlib Require Import ZArith Lia Bool.\n\
         From UltraState Require Import Ranges Majority.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated : Prop := @Proof.Spec.Assumptions _gate_inst.\n\
         Lemma proved : stated.\n\
         Proof.\n\
           unfold stated, Proof.Spec.Assumptions{unfolds}, UltraState.Majority.Member; cbn;\n\
           repeat match goal with |- _ /\\ _ => split end;\n\
           try reflexivity; try discriminate; try lia; try tauto; try congruence.\n\
         Qed.\n"
    );
    text.push_str(print_assumptions());
    text
}

/// Probe verifying `Proof.Step_closed.Step_closed` against the gate-owned statement.
pub(crate) fn probe_step_closed(spec: &PrintedCoreSpec, instance: &str) -> String {
    let event_hyp = if spec.is_cluster() {
        "(Proof.Spec.LocalEventOK e \\/ exists m, Proof.Spec.MessageOK m /\\ e = Proof.Spec.of_message m)"
    } else {
        "Proof.Spec.EventOK e"
    };
    let out_elem = spec.out_elem_type();
    let mut text = format!(
        "From Stdlib Require Import ZArith List.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated : Prop :=\n\
           forall (s : Proof.Spec.Node) (e : Proof.Spec.Event),\n\
             Proof.Spec.NodeOK s ->\n\
             {event_hyp} ->\n\
             Proof.Spec.NodeOK (Proof.Spec.node (Proof.Spec.Step s e)) /\\\n\
             List.Forall Proof.Spec.{out_elem}OK (Proof.Spec.out (Proof.Spec.Step s e)).\n\
         From Proof Require Step_closed.\n\
         Definition proved : stated := @Proof.Step_closed.Step_closed.\n"
    );
    text.push_str(print_assumptions());
    text
}

/// Probe verifying every lemma of `module` against its generated statement from `--files DIR`.
pub(crate) fn probe_generated_lemmas(
    module: &str,
    lemmas: &[ExtractedLemma],
    instance: &str,
) -> String {
    let mut text = format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec.\n\
         Import ListNotations.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n"
    );
    for lemma in lemmas {
        text.push_str(&format!(
            "Definition stated_{} : Prop :=\n  {}.\n",
            lemma.name(),
            lemma.statement()
        ));
    }
    text.push_str(&format!("From Proof Require {module}.\n"));
    let mut proved_names = Vec::with_capacity(lemmas.len());
    for lemma in lemmas {
        let name = lemma.name();
        text.push_str(&format!(
            "Definition proved_{name} : stated_{name} := @Proof.{module}.{name}.\n"
        ));
        proved_names.push(format!("proved_{name}"));
    }
    text.push_str(&format!(
        "Definition proved := ({}, tt).\n",
        proved_names.join(", ")
    ));
    text.push_str(print_assumptions());
    text
}

/// Probe verifying `Proof.Step_reads_<Arm>.Step_reads_<Arm>` against the gate-owned statement
/// parameterized by `contract.reads()` and `contract.field_bounds()`.
pub(crate) fn probe_step_reads(
    spec: &PrintedCoreSpec,
    variant: &CoreVariant,
    contract: &ArmContract,
    instance: &str,
) -> String {
    let arm = variant.name();
    let arg_binders: Vec<String> = variant
        .param_types()
        .iter()
        .enumerate()
        .map(|(i, ty)| format!("(a{i} : {ty})"))
        .collect();
    let arg_names: Vec<String> = (0..variant.param_types().len())
        .map(|i| format!("a{i}"))
        .collect();
    let (ev_expr, ev_hyp) = event_expr_and_hyp(spec, arm, &arg_names);
    let mut agree = Vec::new();
    let mut concls = vec![format!(
        "Proof.Spec.out (Proof.Spec.Step s {ev_expr}) = Proof.Spec.out (Proof.Spec.Step t {ev_expr})"
    )];
    for field in spec.node_fields() {
        let fname = field.name();
        let bounds = contract
            .field_bounds()
            .get(fname)
            .unwrap_or(&FieldBounds::Plain);
        if contract.reads().contains(fname) {
            agree.push(agree_clause(fname, bounds));
            concls.push(eq_after_clause(fname, bounds, &ev_expr));
        } else {
            concls.push(kept_after_clause(fname, bounds, &ev_expr));
        }
    }
    let binders = if arg_binders.is_empty() {
        "(s t : Proof.Spec.Node)".to_owned()
    } else {
        format!("(s t : Proof.Spec.Node) {}", arg_binders.join(" "))
    };
    let hyps = if agree.is_empty() {
        format!("Proof.Spec.NodeOK s -> Proof.Spec.NodeOK t -> {ev_hyp} ->")
    } else {
        format!(
            "Proof.Spec.NodeOK s -> Proof.Spec.NodeOK t -> {ev_hyp} ->\n  {} ->",
            agree.join(" ->\n  ")
        )
    };
    let mut text = format!(
        "From Stdlib Require Import ZArith List.\n\
         From UltraStep Require Import Step.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated : Prop :=\n\
           forall {binders},\n\
             {hyps}\n\
             {}.\n\
         From Proof Require Step_reads_{arm}.\n\
         Definition proved : stated := @Proof.Step_reads_{arm}.Step_reads_{arm}.\n",
        concls.join(" /\\\n  ")
    );
    text.push_str(print_assumptions());
    text
}

/// Probe verifying `Proof.Lib.lib_ok` and evaluating `List.length Proof.Lib.lib_checks` (> 0).
pub(crate) fn probe_lib() -> String {
    let mut text = "\
From Stdlib Require Import List Bool Arith.
From Proof Require Lib.
Definition proved :
  List.forallb (fun b => b) Proof.Lib.lib_checks = true /\\
  Proof.Lib.lib_case_count = List.length Proof.Lib.lib_checks /\\
  Nat.ltb 0 (List.length Proof.Lib.lib_checks) = true.
Proof.
  split; [exact Proof.Lib.lib_ok | split; vm_compute; reflexivity].
Qed.
"
    .to_owned();
    text.push_str(print_assumptions());
    text.push_str("Eval vm_compute in (List.length Proof.Lib.lib_checks).\n");
    text
}

/// Probe verifying `Proof.Init.init_ok` and evaluating `List.length Proof.Init.init_cases` (> 0).
pub(crate) fn probe_init(spec: &PrintedCoreSpec, instance: &str) -> String {
    let check_fn = if spec.init_takes_param() {
        "fun '(p, n) => Proof.Names.node_eqb (Proof.Spec.InitNode p) n"
    } else {
        "fun n => Proof.Names.node_eqb Proof.Spec.InitNode n"
    };
    let mut text = format!(
        "From Stdlib Require Import ZArith List Bool Arith.\n\
         From Proof Require Import Spec.\n\
         From Proof Require Names Init.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition proved :\n\
           List.forallb ({check_fn}) Proof.Init.init_cases = true /\\\n\
           Nat.ltb 0%nat (List.length Proof.Init.init_cases) = true.\n\
         Proof.\n\
           split; [exact Proof.Init.init_ok | vm_compute; reflexivity].\n\
         Qed.\n"
    );
    text.push_str(print_assumptions());
    text.push_str(
        "Close Scope Z_scope.\nEval vm_compute in (List.length Proof.Init.init_cases).\n",
    );
    text
}

/// Probe verifying `Proof.Cases_<Arm>.check_<Arm>_all` against `Proof.Spec.Step` and evaluating
/// `Proof.Cases_<Arm>.cases_<Arm>_count`.
pub(crate) fn probe_cases(arm: &str, instance: &str) -> String {
    let mut text = format!(
        "From Stdlib Require Import ZArith List Bool Arith.\n\
         From Proof Require Import Spec.\n\
         From Proof Require Names Cases_{arm}.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated : Prop :=\n\
           List.forallb (fun '((s, e), r) => Proof.Names.node_out_eqb (Proof.Spec.Step s e) r)\n\
             Proof.Cases_{arm}.cases_{arm} = true.\n\
         Definition proved : stated := Proof.Cases_{arm}.check_{arm}_all.\n"
    );
    text.push_str(print_assumptions());
    text.push_str(&format!(
        "Close Scope Z_scope.\nEval vm_compute in Proof.Cases_{arm}.cases_{arm}_count.\n"
    ));
    text
}

/// Probe verifying `Proof.Cover_<Arm>.Cover_<Arm>` against the gate-owned statement and proving
/// singleton obligations for every unread field not named in `contract.cover_diff_fields()`.
pub(crate) fn probe_cover(
    spec: &PrintedCoreSpec,
    variant: &CoreVariant,
    contract: &ArmContract,
    domain_bounds: &BTreeMap<String, FieldBounds>,
    instance: &str,
) -> String {
    let arm = variant.name();
    let arg_binders: Vec<String> = variant
        .param_types()
        .iter()
        .enumerate()
        .map(|(i, ty)| format!("(a{i} : {ty})"))
        .collect();
    let arg_names: Vec<String> = (0..variant.param_types().len())
        .map(|i| format!("a{i}"))
        .collect();
    let (ev_expr, ev_hyp) = cover_event_expr_and_hyp(spec, arm, &arg_names);
    let cases_list = format!("(List.map fst Proof.Cases_{arm}.cases_{arm})");
    let (body, singletons, singleton_names) =
        build_cover_body(spec, contract, domain_bounds, &ev_expr, &cases_list);
    let binders = if arg_binders.is_empty() {
        "(s : Proof.Spec.Node)".to_owned()
    } else {
        format!("(s : Proof.Spec.Node) {}", arg_binders.join(" "))
    };
    let mut text = format!(
        "From Stdlib Require Import ZArith Lia List.\n\
         From UltraState Require Import Ranges Majority.\n\
         From Proof Require Import Spec.\n\
         From Proof Require Cases_{arm}.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated : Prop :=\n\
           forall {binders},\n\
             Proof.Spec.NodeOK s -> {ev_hyp} ->\n\
             {body}.\n"
    );
    for lemma in &singletons {
        text.push_str(lemma);
    }
    text.push_str(&format!(
        "From Proof Require Cover_{arm}.\n\
         Definition proved_cover : stated := @Proof.Cover_{arm}.Cover_{arm}.\n"
    ));
    if singleton_names.is_empty() {
        text.push_str("Definition proved := proved_cover.\n");
    } else {
        text.push_str(&format!(
            "Definition proved := (proved_cover, {}).\n",
            singleton_names.join(", ")
        ));
    }
    text.push_str(print_assumptions());
    text
}

fn build_cover_body(
    spec: &PrintedCoreSpec,
    contract: &ArmContract,
    domain_bounds: &BTreeMap<String, FieldBounds>,
    ev_expr: &str,
    cases_list: &str,
) -> (String, Vec<String>, Vec<String>) {
    let mut match_c = vec![format!("snd c = {ev_expr}")];
    let mut match_c2 = vec![format!("snd c' = {ev_expr}")];
    let mut diff_props = Vec::new();
    let mut singletons = Vec::new();
    let mut singleton_names = Vec::new();
    for field in spec.node_fields() {
        let fname = field.name();
        let bounds = domain_bounds.get(fname).unwrap_or(&FieldBounds::Plain);
        if contract.reads().contains(fname) {
            match_c.push(cover_eq_clause(fname, bounds, "c"));
            match_c2.push(cover_eq_clause(fname, bounds, "c'"));
        } else if contract.is_cover2() && contract.cover_diff_fields().contains(fname) {
            diff_props.push(cover_diff_clause(fname, bounds));
        } else {
            let sname = format!("unread_singleton_{fname}");
            singletons.push(singleton_lemma(&sname, field, bounds));
            singleton_names.push(sname);
        }
    }
    let body = if contract.is_cover2() {
        let diff = if diff_props.is_empty() {
            "True".to_owned()
        } else {
            diff_props.join(" /\\ ")
        };
        format!(
            "exists c c', List.In c {cases_list} /\\ List.In c' {cases_list} /\\\n\
               {} /\\ {} /\\\n\
               {diff}",
            match_c.join(" /\\ "),
            match_c2.join(" /\\ ")
        )
    } else {
        format!(
            "exists c, List.In c {cases_list} /\\ {}",
            match_c.join(" /\\ ")
        )
    };
    (body, singletons, singleton_names)
}
