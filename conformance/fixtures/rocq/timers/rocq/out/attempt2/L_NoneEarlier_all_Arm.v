(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush Inv TypeOK_table NoneEarlier_all Inv_3.
Import ListNotations.
Open Scope Z_scope.

Lemma L_NoneEarlier_all_Arm : forall C : Constants, Assumptions -> forall st st' a1 a2,
  Invariant st ->
  Slot a1 /\ 0 <= a2 <= MaxTime -> Take (Arm a1 a2) st st' -> NoneEarlier_all st'.
Proof.
  intros. begin_step.
  unfold Invariant, TypeOK_table, NoneEarlier_all, Inv_3 in *.
  crush.
Qed.
