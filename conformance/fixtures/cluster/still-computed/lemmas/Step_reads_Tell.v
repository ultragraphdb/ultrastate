(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool.
From UltraState Require Import Ranges Majority Update Finite Sequences Tables Tactic.
From UltraStep Require Import Step.
From Proof Require Import Spec Names.
Open Scope Z_scope.

Local Instance _inst : Constants := mkConstants 2 2.

Lemma Step_reads_Tell : forall (s t : Node) (a_server : Z),
NodeOK s -> NodeOK t -> LocalEventOK (Tell a_server) ->
  me s = me t ->
  count s = count t ->
out (Step s (Tell a_server)) = out (Step t (Tell a_server)) /\
  me (node (Step s (Tell a_server))) = me (node (Step t (Tell a_server))) /\
  count (node (Step s (Tell a_server))) = count (node (Step t (Tell a_server))) /\
  kept_or_same (heard s) (heard (node (Step s (Tell a_server)))) (heard t) (heard (node (Step t (Tell a_server)))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
