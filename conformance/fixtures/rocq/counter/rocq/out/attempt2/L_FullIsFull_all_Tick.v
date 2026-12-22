(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush Inv TypeOK_nodes TypeOK_net TypeOK_full Inv_2
  HeardOfFull_all FullIsFull_all Inv_5.
Import ListNotations.
Open Scope Z_scope.

Lemma L_FullIsFull_all_Tick : forall C : Constants, Assumptions -> forall st st' p,
  Invariant st ->
  Server p -> True -> Moves p (Tick) st st' -> FullIsFull_all st'.
Proof.
  intros. begin_step.
  unfold Invariant, TypeOK_nodes, TypeOK_net, TypeOK_full, Inv_2, HeardOfFull_all, FullIsFull_all,
  Inv_5 in *.
  crush.
Qed.
