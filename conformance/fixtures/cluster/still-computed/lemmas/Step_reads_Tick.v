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

Lemma Step_reads_Tick : forall (s t : Node),
NodeOK s -> NodeOK t -> LocalEventOK Tick ->
  count s = count t ->
out (Step s Tick) = out (Step t Tick) /\
  kept_or_same (me s) (me (node (Step s Tick))) (me t) (me (node (Step t Tick))) /\
  count (node (Step s Tick)) = count (node (Step t Tick)) /\
  kept_or_same (heard s) (heard (node (Step s Tick))) (heard t) (heard (node (Step t Tick))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
