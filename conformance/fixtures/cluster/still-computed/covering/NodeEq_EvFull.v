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

Lemma Step_NodeEq_EvFull : forall {C : Constants} (s t : Node) (a_to : Z) (a_from : Z),
  Assumptions -> NodeOK s -> MessageOK (Full a_to a_from) -> NodeEq s t ->
  NodeEq (node (Step s (of_message (Full a_to a_from)))) (node (Step t (of_message (Full a_to a_from)))) /\ out (Step s (of_message (Full a_to a_from))) = out (Step t (of_message (Full a_to a_from))).
Proof.
  intros. unfold_spec. unfold_domains. unfold NodeEq in *.
  node_eq_script s t dom_tac.
Qed.
