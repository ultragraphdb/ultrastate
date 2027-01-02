(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
* 
* Licensed under the Apache License, Version 2.0 (the "License").
* SPDX-License-Identifier: Apache-2.0
*)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Cluster Tactic.
From UltraStep Require Import Step.
From UltraCluster Require Import Equal.
From Proof Require Import Spec Names.
Open Scope Z_scope.

Lemma Step_NodeEq_EvBeginBallot : forall {C : Constants} (s t : Node) (a_to : Z) (a_b : Z) (a_q : list (bool)) (a_num : Z) (a_d : Z),
  Assumptions -> NodeOK s -> MessageOK (BeginBallot a_to a_b a_q a_num a_d) -> NodeEq s t ->
  NodeEq (node (Step s (of_message (BeginBallot a_to a_b a_q a_num a_d)))) (node (Step t (of_message (BeginBallot a_to a_b a_q a_num a_d)))) /\ out (Step s (of_message (BeginBallot a_to a_b a_q a_num a_d))) = out (Step t (of_message (BeginBallot a_to a_b a_q a_num a_d))).
Proof.
  intros. unfold_spec. unfold_domains. unfold NodeEq in *.
  node_eq_script s t dom_tac.
Qed.
