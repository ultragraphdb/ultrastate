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

Lemma P_FirstIsEarliest : forall C : Constants, Assumptions ->
  forall st, Invariant st -> FirstIsEarliest st.
Proof.
  intros C HA st H. unfold FirstIsEarliest.
  unfold Invariant, TypeOK_table, NoneEarlier_all, Inv_3 in *.
  apart H. first [ regroup | unfold Assumptions in *; crush ].
Qed.
