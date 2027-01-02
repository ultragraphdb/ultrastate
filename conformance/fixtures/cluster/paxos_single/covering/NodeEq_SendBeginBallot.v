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

Lemma Step_NodeEq_SendBeginBallot : forall {C : Constants} (s t : Node) (a_to : Z),
  Assumptions -> NodeOK s -> LocalEventOK (SendBeginBallot a_to) -> NodeEq s t ->
  NodeEq (node (Step s (SendBeginBallot a_to))) (node (Step t (SendBeginBallot a_to))) /\ out (Step s (SendBeginBallot a_to)) = out (Step t (SendBeginBallot a_to)).
Proof.
  intros. unfold_spec. unfold_domains. unfold NodeEq in *.
  node_eq_script s t dom_tac.
Qed.
