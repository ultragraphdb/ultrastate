(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_nodes TypeOK_net TypeOK_full HeardOfFull_all.
Import ListNotations.
Open Scope Z_scope.

Lemma L_HeardOfFull_all_Tell : forall C : Constants, Assumptions -> forall st st' p a1,
  TypeOK_nodes st -> TypeOK_net st -> TypeOK_full st -> HeardOfFull_all st ->
  Server p -> 0 <= a1 <= 0 -> Moves p (Tell a1) st st' -> HeardOfFull_all st'.
Proof.
  intros. begin_step.
  unfold TypeOK_nodes, TypeOK_net, TypeOK_full, HeardOfFull_all in *.
  crush.
Qed.
