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

Lemma L_HeardOfFull_all_Full : forall C : Constants, Assumptions -> forall st st' p a2,
  Invariant st ->
  Server p -> net st (Full p a2) -> Moves p (EvFull p a2) st st' -> HeardOfFull_all st'.
Proof.
  intros. begin_step.
  unfold Invariant, TypeOK_nodes, TypeOK_net, TypeOK_full, Inv_2, HeardOfFull_all, FullIsFull_all,
  Inv_5 in *.
  crush.
Qed.
