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

Local Instance _inst : Constants := mkConstants 2 10 3 100.

Lemma Step_reads_Acquire : forall (s t : Node) (a_client : Z),
NodeOK s -> NodeOK t -> EventOK (Acquire a_client) ->
  now s = now t ->
  holder s = holder t ->
  deadline s = deadline t ->
out (Step s (Acquire a_client)) = out (Step t (Acquire a_client)) /\
  now (node (Step s (Acquire a_client))) = now (node (Step t (Acquire a_client))) /\
  holder (node (Step s (Acquire a_client))) = holder (node (Step t (Acquire a_client))) /\
  deadline (node (Step s (Acquire a_client))) = deadline (node (Step t (Acquire a_client))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
