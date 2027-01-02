// Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License").
// SPDX-License-Identifier: Apache-2.0

//! Gate-owned probe verifying soundness of `Proof.Names.node_eqb` and `Proof.Names.node_out_eqb`.

use std::collections::BTreeMap;

use super::print_assumptions;
use crate::types::core_gate::plan::FieldBounds;
use crate::types::core_gate::printed_core::PrintedCoreSpec;

/// Probe proving soundness of `Proof.Names.node_eqb` and `Proof.Names.node_out_eqb`.
pub(crate) fn probe_names(
    spec: &PrintedCoreSpec,
    domain_bounds: &BTreeMap<String, FieldBounds>,
    instance: &str,
) -> String {
    let node_eq = if spec.has_node_eq() {
        "Proof.Spec.NodeEq".to_owned()
    } else {
        "(@eq Proof.Spec.Node)".to_owned()
    };
    let out_eq = if spec.out_elem_type() == "Node" && spec.has_node_eq() {
        "List.Forall2 Proof.Spec.NodeEq (Proof.Spec.out a) (Proof.Spec.out b)".to_owned()
    } else {
        "Proof.Spec.out a = Proof.Spec.out b".to_owned()
    };
    let node_proof = node_eqb_proof_script(spec, domain_bounds);
    let out_proof = if spec.out_elem_type() == "Node" && spec.has_node_eq() {
        "  intros a b H. unfold Proof.Names.node_out_eqb in H.\n\
           apply Bool.andb_true_iff in H; destruct H as [Hn Ho].\n\
           split; [apply proved_node_eqb; exact Hn |].\n\
           generalize dependent (Proof.Spec.out b); induction (Proof.Spec.out a) as [|x xs IH];\n\
           intros [|y ys] Ho; cbn in Ho; try discriminate Ho;\n\
           [constructor | apply Bool.andb_true_iff in Ho; destruct Ho as [H1 H2];\n\
             constructor; [apply proved_node_eqb; exact H1 | apply IH; exact H2]]."
    } else {
        "  intros a b H. unfold Proof.Names.node_out_eqb in H.\n\
           apply Bool.andb_true_iff in H; destruct H as [Hn Ho].\n\
           split; [apply proved_node_eqb; exact Hn |].\n\
           exact (UltraStep.Cover.same_eq _ _ _ Ho)."
    };
    let mut text = format!(
        "From Stdlib Require Import ZArith Lia List Bool.\n\
         From UltraState Require Import Ranges Majority Finite Tables.\n\
         From UltraStep Require Import Cover.\n\
         From Proof Require Import Spec.\n\
         Open Scope Z_scope.\n\
         Local Instance _gate_inst : Proof.Spec.Constants := {instance}.\n\
         Definition stated_node_eqb (eqb : Proof.Spec.Node -> Proof.Spec.Node -> bool) : Prop :=\n\
           forall a b : Proof.Spec.Node, eqb a b = true -> {node_eq} a b.\n\
         Definition stated_node_out_eqb (eqb : Proof.Spec.NodeOut -> Proof.Spec.NodeOut -> bool) : Prop :=\n\
           forall a b : Proof.Spec.NodeOut, eqb a b = true ->\n\
             {node_eq} (Proof.Spec.node a) (Proof.Spec.node b) /\\ {out_eq}.\n\
         From Proof Require Import Names.\n\
         Lemma proved_node_eqb : stated_node_eqb Proof.Names.node_eqb.\n\
         Proof.\n\
         {node_proof}\n\
         Qed.\n\
         Lemma proved_node_out_eqb : stated_node_out_eqb Proof.Names.node_out_eqb.\n\
         Proof.\n\
         {out_proof}\n\
         Qed.\n\
         Definition proved := (proved_node_eqb, proved_node_out_eqb).\n"
    );
    text.push_str(print_assumptions());
    text
}

fn node_eqb_proof_script(
    spec: &PrintedCoreSpec,
    domain_bounds: &BTreeMap<String, FieldBounds>,
) -> String {
    let mut hints = String::new();
    for field in spec.node_fields() {
        let f = field.name();
        if let Some(bounds) = domain_bounds.get(f) {
            match bounds {
                FieldBounds::Plain => {}
                FieldBounds::Range1 { lo, hi } => {
                    hints.push_str(&format!("  (* field {f} range {lo}..{hi} *)\n"));
                }
                FieldBounds::Range2 {
                    outer_lo,
                    outer_hi,
                    inner_lo,
                    inner_hi,
                } => {
                    hints.push_str(&format!(
                        "  (* field {f} range2 {outer_lo}..{outer_hi}, {inner_lo}..{inner_hi} *)\n"
                    ));
                }
            }
        }
    }
    if !spec.has_node_eq() {
        return format!(
            "  intros a b H. unfold Proof.Names.node_eqb in H.\n\
             {hints}\
               UltraStep.Cover.cover_facts.\n\
               destruct a, b; cbn in *; f_equal; assumption."
        );
    }
    format!(
        "  intros a b H. unfold Proof.Names.node_eqb in H.\n\
         {hints}\
           UltraStep.Cover.cover_facts.\n\
           unfold Proof.Spec.NodeEq, UltraState.Majority.Member; cbn;\n\
           repeat split;\n\
           repeat match goal with\n\
             | |- forall _, _ => intros ? ?\n\
             end;\n\
           first [\n\
             assumption | reflexivity | lia\n\
           | match goal with\n\
             | K : forall u, List.In u (UltraState.Ranges.zr ?lo ?hi) -> _ |- ?f _ ?x ?y = ?f _ ?x ?y =>\n\
                 let Q := fresh in\n\
                 assert (Q := K x (proj2 (UltraState.Ranges.zr_in x lo hi) ltac:(lia)));\n\
                 cbv beta in Q; UltraStep.Cover.cover_facts;\n\
                 match type of Q with\n\
                 | forall v, List.In v (UltraState.Ranges.zr ?lo2 ?hi2) -> _ =>\n\
                     let Q2 := fresh in\n\
                     assert (Q2 := Q y (proj2 (UltraState.Ranges.zr_in y lo2 hi2) ltac:(lia)));\n\
                     cbv beta in Q2; UltraStep.Cover.cover_facts; exact Q2\n\
                 end\n\
             | K : forall u, List.In u (UltraState.Ranges.zr ?lo ?hi) -> _ |- ?f _ ?x = ?f _ ?x =>\n\
                 let Q := fresh in\n\
                 assert (Q := K x (proj2 (UltraState.Ranges.zr_in x lo hi) ltac:(lia)));\n\
                 cbv beta in Q; UltraStep.Cover.cover_facts; exact Q\n\
             end ]."
    )
}
