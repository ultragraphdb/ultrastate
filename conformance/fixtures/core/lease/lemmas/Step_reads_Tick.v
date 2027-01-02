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

Lemma Step_reads_Tick : forall (s t : Node) (a_time : Z),
NodeOK s -> NodeOK t -> EventOK (Tick a_time) ->
  now s = now t ->
out (Step s (Tick a_time)) = out (Step t (Tick a_time)) /\
  now (node (Step s (Tick a_time))) = now (node (Step t (Tick a_time))) /\
  kept_or_same (holder s) (holder (node (Step s (Tick a_time)))) (holder t) (holder (node (Step t (Tick a_time)))) /\
  kept_or_same (deadline s) (deadline (node (Step s (Tick a_time)))) (deadline t) (deadline (node (Step t (Tick a_time)))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
