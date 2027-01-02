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

Lemma Step_reads_Release : forall (s t : Node) (a_client : Z),
NodeOK s -> NodeOK t -> EventOK (Release a_client) ->
  holder s = holder t ->
out (Step s (Release a_client)) = out (Step t (Release a_client)) /\
  kept_or_same (now s) (now (node (Step s (Release a_client)))) (now t) (now (node (Step t (Release a_client)))) /\
  holder (node (Step s (Release a_client))) = holder (node (Step t (Release a_client))) /\
  kept_or_same (deadline s) (deadline (node (Step s (Release a_client)))) (deadline t) (deadline (node (Step t (Release a_client)))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
