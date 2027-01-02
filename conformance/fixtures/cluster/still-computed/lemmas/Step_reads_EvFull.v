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

Lemma Step_reads_EvFull : forall (s t : Node) (a_to : Z) (a_from : Z),
NodeOK s -> NodeOK t -> MessageOK (Full a_to a_from) ->
  heard s = heard t ->
out (Step s (of_message (Full a_to a_from))) = out (Step t (of_message (Full a_to a_from))) /\
  kept_or_same (me s) (me (node (Step s (of_message (Full a_to a_from))))) (me t) (me (node (Step t (of_message (Full a_to a_from))))) /\
  kept_or_same (count s) (count (node (Step s (of_message (Full a_to a_from))))) (count t) (count (node (Step t (of_message (Full a_to a_from))))) /\
  heard (node (Step s (of_message (Full a_to a_from)))) = heard (node (Step t (of_message (Full a_to a_from)))).
Proof.
intros. unfold_spec. unfold_domains. cbn in *. repeat norm_flat.
repeat match goal with H : ?f s = ?f t |- _ => rewrite H end.
reads_script s t dom_tac.
Qed.
