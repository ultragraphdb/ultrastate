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

Lemma Step_NodeEq_Tell : forall {C : Constants} (s t : Node) (a_server : Z),
  Assumptions -> NodeOK s -> LocalEventOK (Tell a_server) -> NodeEq s t ->
  NodeEq (node (Step s (Tell a_server))) (node (Step t (Tell a_server))) /\ out (Step s (Tell a_server)) = out (Step t (Tell a_server)).
Proof.
  intros. unfold_spec. unfold_domains. unfold NodeEq in *.
  node_eq_script s t dom_tac.
Qed.
