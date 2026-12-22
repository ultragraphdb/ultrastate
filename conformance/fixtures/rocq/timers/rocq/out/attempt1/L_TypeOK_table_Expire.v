(* Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
 *
 * Licensed under the Apache License, Version 2.0 (the "License").
 * SPDX-License-Identifier: Apache-2.0
 *)
From Stdlib Require Import ZArith Lia List Bool Setoid.
From UltraState Require Import Ranges Majority Update Finite Cluster Tactic.
From Proof Require Import Spec Terms Crush TypeOK_table.
Import ListNotations.
Open Scope Z_scope.

Lemma L_TypeOK_table_Expire : forall C : Constants, Assumptions -> forall st st' a1,
  TypeOK_table st ->
  0 <= a1 <= MaxTime -> Take (Expire a1) st st' -> TypeOK_table st'.
Proof.
  intros. begin_step.
  unfold TypeOK_table in *.
  crush.
Qed.
