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

Lemma P_HeardOfFull : forall C : Constants, Assumptions ->
  forall st, Invariant st -> HeardOfFull st.
Proof.
  intros C HA st H. unfold HeardOfFull.
  unfold Invariant, TypeOK_nodes, TypeOK_net, TypeOK_full, Inv_2, HeardOfFull_all, FullIsFull_all,
  Inv_5 in *.
  apart H. first [ regroup | unfold Assumptions in *; crush ].
Qed.
